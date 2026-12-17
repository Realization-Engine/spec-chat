using System.Text.Json;
using SpecChat.Language;

namespace SpecChat.VisualExplorer;

public sealed class CollectionAdapter(RepositoryFiles files)
{
    public CollectionView Open(SpecCollectionSnapshot snapshot)
    {
        List<DocumentView> documents =
        [
            new(
                snapshot.Manifest.Path,
                "Manifest",
                "Recorded in source",
                "",
                files.Read(snapshot.Manifest.Path),
                [],
                [],
                [],
                [],
                false,
                "Not parsed")
        ];

        for (int index = 0; index < snapshot.Documents.Count; index++)
        {
            SpecCollectionDocument sourceDocument = snapshot.Documents[index];
            SpecCollectionInventoryEntry inventory = snapshot.Manifest.Inventory[index];
            string path = sourceDocument.Path ?? $"[invalid inventory path {index + 1}]";
            string source = ReadSource(sourceDocument, path, out SpecCollectionDiagnostic? sourceDiagnostic);
            List<VisualNode> nodes = [];
            foreach (SpecCollectionDeclaration declaration in sourceDocument.Declarations)
                AddDeclaration(declaration, null, nodes);

            List<Notice> diagnostics = sourceDocument.Diagnostics.Select(ToNotice).ToList();
            if (sourceDiagnostic is not null)
                diagnostics.Add(ToNotice(sourceDiagnostic));

            List<VisualEdge> edges = ProjectEdges(path, sourceDocument.Declarations, nodes, diagnostics);
            documents.Add(new(
                path,
                inventory.Type,
                inventory.State,
                string.Join(", ", inventory.Dependencies),
                source,
                nodes,
                edges,
                diagnostics,
                [],
                sourceDocument.Availability != SpecCollectionAvailability.Available,
                ToParseStatus(sourceDocument.ParseStatus),
                inventory.Tier));
        }

        return new CollectionView(
            snapshot.SchemaVersion.ToString(System.Globalization.CultureInfo.InvariantCulture),
            snapshot.Manifest.System,
            snapshot.Manifest.Path,
            documents,
            snapshot.Manifest.Diagnostics.Select(ToNotice).ToList());
    }

    private string ReadSource(
        SpecCollectionDocument document,
        string path,
        out SpecCollectionDiagnostic? diagnostic)
    {
        diagnostic = null;
        if (document.Availability != SpecCollectionAvailability.Available)
            return "";

        try
        {
            return files.Read(path);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or ArgumentException)
        {
            diagnostic = new SpecCollectionDiagnostic(
                "warning",
                $"Original source could not be reopened for viewing: {error.Message}",
                new SpecCollectionSource(path, 1, 1));
            return "";
        }
    }

    private static void AddDeclaration(
        SpecCollectionDeclaration declaration,
        string? parentId,
        List<VisualNode> nodes)
    {
        string kind = DisplayKind(declaration.Kind);
        string name = declaration.Name ?? kind;
        string description = GetString(declaration.Details, "responsibility")
            ?? GetString(declaration.Details, "description")
            ?? "";
        SourceRef source = ToSource(declaration.Source);
        List<Detail> details = declaration.Details
            .Select(pair => new Detail(
                DisplayKind(pair.Key),
                DisplayKind(pair.Key),
                FormatValue(pair.Value),
                source))
            .ToList();

        nodes.Add(new(
            declaration.Id,
            name,
            kind,
            parentId,
            description,
            source,
            details));

        foreach (SpecCollectionDeclaration member in declaration.Members)
            AddDeclaration(member, declaration.Id, nodes);
    }

    private static List<VisualEdge> ProjectEdges(
        string path,
        IReadOnlyList<SpecCollectionDeclaration> declarations,
        IReadOnlyList<VisualNode> nodes,
        List<Notice> diagnostics)
    {
        List<(string From, string To, string Kind, string Description, SpecCollectionSource Source)> pending = [];
        foreach (SpecCollectionDeclaration declaration in Flatten(declarations))
        {
            if (declaration.Kind == "topologyRule")
            {
                string? direction = GetString(declaration.Details, "kind");
                string? source = GetString(declaration.Details, "source");
                string? target = GetString(declaration.Details, "target");
                if (direction is "allow" or "deny" && source is not null && target is not null)
                    pending.Add((source, target, $"{direction} policy",
                        GetString(declaration.Details, "description") ?? "", declaration.Source));
            }
            else if (declaration.Kind == "relationship")
            {
                string? source = GetString(declaration.Details, "source");
                string? target = GetString(declaration.Details, "target");
                if (source is not null && target is not null)
                    pending.Add((source, target, "relationship",
                        GetString(declaration.Details, "description") ?? "", declaration.Source));
            }
        }

        List<VisualEdge> edges = [];
        foreach (var edge in pending)
        {
            VisualNode? from = Resolve(edge.From);
            VisualNode? to = Resolve(edge.To);
            bool resolved = from is not null && to is not null;
            edges.Add(new(
                $"{path}:edge:{edges.Count}",
                from?.Id ?? edge.From,
                to?.Id ?? edge.To,
                edge.Kind,
                edge.Description,
                ToSource(edge.Source),
                resolved));
            if (!resolved)
            {
                diagnostics.Add(new Notice(
                    "warning",
                    $"Unresolved or ambiguous relationship: {edge.From} -> {edge.To}. Resolution is document-local.",
                    ToSource(edge.Source)));
            }
        }

        return edges;

        VisualNode? Resolve(string name)
        {
            List<VisualNode> matches = nodes
                .Where(node => node.Name == name && node.Kind is
                    "System" or "Authored component" or "Consumed component" or "Person" or "ExternalSystem")
                .ToList();
            return matches.Count == 1 ? matches[0] : null;
        }
    }

    private static IEnumerable<SpecCollectionDeclaration> Flatten(
        IEnumerable<SpecCollectionDeclaration> declarations)
    {
        foreach (SpecCollectionDeclaration declaration in declarations)
        {
            yield return declaration;
            foreach (SpecCollectionDeclaration member in Flatten(declaration.Members))
                yield return member;
        }
    }

    private static string ToParseStatus(SpecCollectionParseStatus status) => status switch
    {
        SpecCollectionParseStatus.Complete => "Parsed (not verified)",
        SpecCollectionParseStatus.Partial => "Partial parse",
        SpecCollectionParseStatus.Failed => "Failed parse",
        _ => "Not parsed",
    };

    private static Notice ToNotice(SpecCollectionDiagnostic diagnostic) =>
        new(
            diagnostic.Severity,
            diagnostic.Message,
            diagnostic.Source is null
                ? new SourceRef("", 1, 1)
                : ToSource(diagnostic.Source));

    private static SourceRef ToSource(SpecCollectionSource source) =>
        new(source.Path, Math.Max(1, source.Line), Math.Max(1, source.Column));

    private static string DisplayKind(string value) => value switch
    {
        "authoredComponent" => "Authored component",
        "consumedComponent" => "Consumed component",
        _ => string.Concat(value.Select((character, index) =>
            index > 0 && char.IsUpper(character) ? $" {char.ToLowerInvariant(character)}" : character.ToString()))
            .Replace("  ", " ", StringComparison.Ordinal)
            .TrimStart() is string display && display.Length > 0
                ? char.ToUpperInvariant(display[0]) + display[1..]
                : value,
    };

    private static string? GetString(IReadOnlyDictionary<string, JsonElement> details, string key) =>
        details.TryGetValue(key, out JsonElement value) && value.ValueKind == JsonValueKind.String
            ? value.GetString()
            : null;

    private static string FormatValue(JsonElement value) => value.ValueKind switch
    {
        JsonValueKind.String => value.GetString() ?? "",
        JsonValueKind.Array => string.Join(", ", value.EnumerateArray().Select(FormatValue)),
        JsonValueKind.Null or JsonValueKind.Undefined => "",
        _ => value.ToString(),
    };
}
