use ferroui_designer_core::{Document, NodeId};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{self, Read};

#[derive(Clone, Debug)]
struct SourceLocation {
    path: String,
    line: u64,
    column: u64,
}

#[derive(Clone, Debug)]
struct Marker {
    replacement: String,
    source: SourceLocation,
    anchor: String,
}

#[derive(Clone, Debug)]
struct ControlSource {
    source: SourceLocation,
    direct: bool,
}

#[derive(Debug)]
struct Edit {
    start: usize,
    end: usize,
    replacement: String,
}

fn source_location(value: &Value) -> Result<SourceLocation, String> {
    Ok(SourceLocation {
        path: value
            .get("path")
            .and_then(Value::as_str)
            .ok_or("Source path is missing")?
            .to_owned(),
        line: value
            .get("line")
            .and_then(Value::as_u64)
            .ok_or("Source line is missing")?,
        column: value
            .get("column")
            .and_then(Value::as_u64)
            .ok_or("Source column is missing")?,
    })
}

fn source_json(source: &SourceLocation) -> Value {
    json!({"path": source.path, "line": source.line, "column": source.column})
}

fn control(
    doc: &Document,
    id: NodeId,
    sources: &HashMap<String, ControlSource>,
) -> Value {
    let node = doc.ast().node(id).expect("child id from this document");
    let children: Vec<_> = node
        .children
        .iter()
        .filter(|child| {
            doc.ast()
                .node(**child)
                .is_some_and(|child_node| child_node.kind == ferroui_designer_core::NodeKind::Element)
        })
        .map(|child| control(doc, *child, sources))
        .collect();
    let name = node.xaml_name().unwrap_or_default();
    let source = sources.get(name);
    json!({"id": id, "type": node.local_name(), "name": node.xaml_name(),
        "text": node.attribute("Text").or_else(|| node.attribute("Content")), "start": node.opening_span.start,
        "end": node.opening_span.end,
        "source": source.map(|item| source_json(&item.source)),
        "sourceKind": source.map(|item| if item.direct {"direct"} else {"inherited"}),
        "children": children})
}

fn elements(doc: &Document, id: NodeId) -> Vec<NodeId> {
    doc.ast()
        .node(id)
        .into_iter()
        .flat_map(|node| node.children.iter())
        .filter_map(|child| {
            doc.ast()
                .node(*child)
                .filter(|node| node.kind == ferroui_designer_core::NodeKind::Element)
                .map(|_| *child)
        })
        .collect()
}

fn has_binding(doc: &Document, id: NodeId, binding: &str) -> bool {
    doc.ast().subtree(id).any(|node| {
        node.attributes.iter().any(|attribute| attribute.value.contains(binding))
    })
}

fn generated_content(full_xaml: &str, doc: &Document) -> Result<String, String> {
    let root = doc
        .ast()
        .node(doc.ast().root())
        .ok_or("Generated XAML has no document root")?;
    if root.local_name() != "UserControl" {
        return Err("LeanUI generated XAML must have a UserControl root".to_owned());
    }

    let scroll = elements(doc, root.id)
        .into_iter()
        .find(|id| {
            doc.ast()
                .node(*id)
                .is_some_and(|node| node.local_name() == "ScrollViewer")
        })
        .ok_or("LeanUI generated XAML has no ScrollViewer")?;
    let panel = elements(doc, scroll)
        .into_iter()
        .find(|id| {
            doc.ast().node(*id).is_some_and(|node| {
                node.local_name() == "StackPanel" && node.attribute("Padding") == Some("20")
            })
        })
        .ok_or("LeanUI generated XAML has no generated content panel")?;

    let panel_node = doc.ast().node(panel).expect("content panel exists");
    let contents: Vec<&str> = panel_node
        .children
        .iter()
        .filter_map(|id| doc.ast().node(*id))
        .filter(|node| node.kind == ferroui_designer_core::NodeKind::Element)
        .filter(|node| !has_binding(doc, node.id, "proof_status_text"))
        .map(|node| &full_xaml[node.span.range()])
        .collect();
    if contents.is_empty() {
        return Err("LeanUI generated XAML has no presentation controls".to_owned());
    }

    let namespaces = root
        .attributes
        .iter()
        .filter(|attribute| attribute.is_namespace())
        .map(|attribute| {
            format!(
                "{}=\"{}\"",
                attribute.name,
                escape_xml_attribute(&attribute.value)
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    Ok(format!(
        "<UserControl {namespaces}>\n<ScrollViewer>\n{}\n</ScrollViewer>\n</UserControl>",
        contents.join("\n")
    ))
}

fn escape_xml_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn nearest_anchor(doc: &Document, id: NodeId, anchor: &str) -> Option<NodeId> {
    let target = match anchor {
        "card" => "Border",
        "accordion" => "Expander",
        "button" => "Button",
        "text" => "TextBlock",
        _ => return None,
    };
    let mut current = Some(id);
    while let Some(current_id) = current {
        let node = doc.ast().node(current_id)?;
        if node.kind == ferroui_designer_core::NodeKind::Element && node.local_name() == target {
            return Some(current_id);
        }
        current = node.parent;
    }
    None
}

fn collect_sources(
    doc: &Document,
    id: NodeId,
    inherited: &SourceLocation,
    anchors: &HashMap<NodeId, SourceLocation>,
    output: &mut Vec<(NodeId, ControlSource)>,
) {
    let Some(node) = doc.ast().node(id) else {
        return;
    };
    let mut child_source = inherited.clone();
    if node.kind == ferroui_designer_core::NodeKind::Element {
        let direct = anchors.get(&id);
        let location = direct.unwrap_or(inherited).clone();
        output.push((
            id,
            ControlSource {
                source: location.clone(),
                direct: direct.is_some(),
            },
        ));
        child_source = location;
    }
    for child in &node.children {
        collect_sources(doc, *child, &child_source, anchors, output);
    }
}

fn source_slug(path: &str) -> String {
    path.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

fn apply_edits(source: &str, mut edits: Vec<Edit>) -> Result<String, String> {
    edits.sort_by(|left, right| right.start.cmp(&left.start));
    let mut output = source.to_owned();
    for edit in edits {
        if edit.start > edit.end || edit.end > output.len() {
            return Err("XAML edit span is outside the source document".to_owned());
        }
        output.replace_range(edit.start..edit.end, &edit.replacement);
    }
    Ok(output)
}

fn transform_xaml(
    full_xaml: &str,
    marker_values: &Value,
    default_source: SourceLocation,
) -> Result<(String, HashMap<String, ControlSource>), String> {
    let full_doc = Document::new(full_xaml).map_err(|error| error.to_string())?;
    let content = generated_content(full_xaml, &full_doc)?;
    let doc = Document::new(content.clone()).map_err(|error| error.to_string())?;
    let mut markers = HashMap::new();
    if let Some(entries) = marker_values.as_object() {
        for (marker, value) in entries {
            markers.insert(
                marker.clone(),
                Marker {
                    replacement: value
                        .get("replacement")
                        .and_then(Value::as_str)
                        .ok_or_else(|| format!("Replacement for {marker} is missing"))?
                        .to_owned(),
                    source: source_location(
                        value.get("source").ok_or_else(|| format!("Source for {marker} is missing"))?,
                    )?,
                    anchor: value
                        .get("anchor")
                        .and_then(Value::as_str)
                        .ok_or_else(|| format!("Anchor for {marker} is missing"))?
                        .to_owned(),
                },
            );
        }
    }

    let mut anchors = HashMap::new();
    let mut edits = Vec::new();
    for node in doc.ast().elements() {
        for attribute in &node.attributes {
            for (marker, value) in &markers {
                if !attribute.value.contains(marker) {
                    continue;
                }
                let anchor = nearest_anchor(&doc, node.id, &value.anchor)
                    .ok_or_else(|| format!("Cannot locate {} control for {marker}", value.anchor))?;
                anchors.insert(anchor, value.source.clone());
                let raw = &content[attribute.value_span.range()];
                for (offset, _) in raw.match_indices(marker) {
                    let start = attribute.value_span.start + offset;
                    edits.push(Edit {
                        start,
                        end: start + marker.len(),
                        replacement: value.replacement.clone(),
                    });
                }
            }
        }
    }

    let mut assigned = Vec::new();
    collect_sources(
        &doc,
        doc.ast().root(),
        &default_source,
        &anchors,
        &mut assigned,
    );
    let mut existing_names: HashSet<String> = doc
        .ast()
        .elements()
        .filter_map(|node| node.xaml_name().map(str::to_owned))
        .collect();
    let mut source_by_name = HashMap::new();
    let mut controls_by_source = HashMap::<(String, u64, u64), usize>::new();
    for (id, source) in assigned {
        let node = doc.ast().node(id).expect("element id from this document");
        let name = if let Some(name) = node.xaml_name() {
            name.to_owned()
        } else {
            let source_key = (
                source.source.path.clone(),
                source.source.line,
                source.source.column,
            );
            let ordinal = controls_by_source.entry(source_key).or_default();
            let mut candidate = format!(
                "specchat_{}_l{}_c{}_{}",
                source_slug(&source.source.path),
                source.source.line,
                source.source.column,
                *ordinal
            );
            *ordinal += 1;
            while existing_names.contains(&candidate) {
                candidate.push('_');
            }
            existing_names.insert(candidate.clone());
            let insertion = node.opening_span.end - if node.self_closing { 2 } else { 1 };
            edits.push(Edit {
                start: insertion,
                end: insertion,
                replacement: format!(" x:Name=\"{candidate}\""),
            });
            candidate
        };
        if source_by_name.insert(name.clone(), source).is_some() {
            return Err(format!("Duplicate XAML control name: {name}"));
        }
    }

    Ok((apply_edits(&content, edits)?, source_by_name))
}

fn inspect_xaml(xaml: &str) -> Result<Value, String> {
    let doc = Document::new(xaml).map_err(|error| error.to_string())?;
    let root = doc
        .ast()
        .node(doc.ast().root())
        .ok_or("XAML has no document root")?;
    let class_name = root.attribute("x:Class").or_else(|| root.attribute("Class"));
    let names = doc
        .ast()
        .elements()
        .filter_map(|node| node.xaml_name())
        .collect::<Vec<_>>();
    Ok(json!({
        "rootType": root.local_name(),
        "className": class_name,
        "name": class_name.and_then(|name| name.rsplit(['.', ':']).next()),
        "route": root.attribute("Route").or_else(|| root.attribute("route")),
        "namedControls": names
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let request: Value = serde_json::from_str(&input)?;
    match request.get("mode").and_then(Value::as_str) {
        Some("inspect") => {
            let xaml = request
                .get("xaml")
                .and_then(Value::as_str)
                .ok_or("XAML input is missing")?;
            println!("{}", inspect_xaml(xaml).map_err(io::Error::other)?);
        }
        Some("presentation") => {
            let full_xaml = request
                .get("xaml")
                .and_then(Value::as_str)
                .ok_or("XAML input is missing")?;
            let default_source = source_location(
                request
                    .get("defaultSource")
                    .ok_or("Default source location is missing")?,
            )
            .map_err(io::Error::other)?;
            let (xaml, sources) = transform_xaml(
                full_xaml,
                request.get("xamlMarkers").unwrap_or(&Value::Null),
                default_source,
            )
            .map_err(io::Error::other)?;
            let doc = Document::new(xaml.clone())?;
            let tree = control(&doc, doc.ast().root(), &sources);
            println!("{}", json!({"xaml": xaml, "tree": tree}));
        }
        _ => return Err("Request mode must be 'inspect' or 'presentation'".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_full_leanui_xaml_and_maps_every_control_to_source() {
        let full_xaml = r#"
<UserControl xmlns="https://github.com/wieslawsoltes/ferroui"
    xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
    xmlns:vm="clr-namespace:view_models">
    <ScrollViewer>
        <StackPanel Spacing="12" Padding="20">
            <Border Padding="16">
                <StackPanel>
                    <TextBlock Text="SPECCHAT_LITERAL_1_" />
                    <Button Content="SPECCHAT_LITERAL_2_" />
                </StackPanel>
            </Border>
            <Border>
                <TextBlock Text="{CompiledBinding proof_status_text}" />
            </Border>
        </StackPanel>
    </ScrollViewer>
</UserControl>"#;
        let markers = json!({
            "SPECCHAT_LITERAL_1_": {
                "replacement":"TodoApp &amp; Tasks",
                "source":{"path":"TodoApp.spec.md","line":42,"column":5},
                "anchor":"card"
            },
            "SPECCHAT_LITERAL_2_": {
                "replacement":"Inspect TodoApp",
                "source":{"path":"TodoApp.spec.md","line":57,"column":9},
                "anchor":"button"
            }
        });
        let default = SourceLocation {
            path:"TodoApp.spec.md".to_owned(),
            line:1,
            column:1
        };

        let (xaml,sources)=transform_xaml(full_xaml,&markers,default).unwrap();
        let doc=Document::new(xaml.clone()).unwrap();
        let tree=control(&doc,doc.ast().root(),&sources);
        assert!(!xaml.contains("SPECCHAT_LITERAL_"));
        assert!(!xaml.contains("proof_status_text"));
        assert!(xaml.contains("TodoApp &amp; Tasks"));
        assert_eq!(
            doc.ast().elements().filter(|node| node.kind==ferroui_designer_core::NodeKind::Element).count(),
            sources.len()
        );
        assert!(doc.ast().elements().all(|node| node.xaml_name().is_some()));

        fn assert_source(node:&Value) {
            assert!(node.get("source").is_some_and(|source| source.is_object()));
            for child in node["children"].as_array().unwrap() {
                assert_source(child);
            }
        }
        assert_source(&tree);
        let controls=doc.ast().elements().filter_map(|node| {
            let name=node.xaml_name()?;
            sources.get(name).map(|source|(node.local_name().to_owned(),source))
        }).collect::<Vec<_>>();
        assert!(controls.iter().any(|(kind,source)|
            kind=="Border" && source.direct && source.source.line==42));
        assert!(controls.iter().any(|(kind,source)|
            kind=="Button" && source.direct && source.source.line==57));
        assert!(controls.iter().any(|(kind,source)|
            kind=="StackPanel" && !source.direct && source.source.line==42));
    }

    #[test]
    fn inspect_reports_xaml_page_identity_and_named_controls() {
        let result=inspect_xaml(r#"
<Page xmlns="https://github.com/wieslawsoltes/ferroui"
    xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
    x:Class="PizzaShop.Client.MenuPage"
    Route="/menu">
    <Button x:Name="MenuFilter" />
</Page>"#).unwrap();
        assert_eq!(result["rootType"],"Page");
        assert_eq!(result["className"],"PizzaShop.Client.MenuPage");
        assert_eq!(result["name"],"MenuPage");
        assert_eq!(result["route"],"/menu");
        assert_eq!(result["namedControls"][0],"MenuFilter");
    }
}
