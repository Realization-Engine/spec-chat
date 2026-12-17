namespace SpecChat.VisualExplorer;

public sealed record SourceRef(string Path, int Line, int Column);
public sealed record Notice(string Severity, string Message, SourceRef Source);
public sealed record Detail(string Kind, string Title, string Text, SourceRef Source, string? DisplayText = null);
public sealed record VisualNode(string Id, string Name, string Kind, string? ParentId,
    string Description, SourceRef Source, List<Detail> Details);
public sealed record VisualEdge(string Id, string From, string To, string Kind,
    string Description, SourceRef Source, bool Resolved);
public sealed record DocumentView(string Path, string Type, string State, string Dependencies,
    string Source, List<VisualNode> Nodes, List<VisualEdge> Edges, List<Notice> Diagnostics,
    List<string> Unprojected, bool Missing, string ParseStatus = "Not parsed", int? Tier = null);
public sealed record CollectionView(string SchemaVersion, string Title, string EntryPath,
    List<DocumentView> Documents, List<Notice> Diagnostics);
