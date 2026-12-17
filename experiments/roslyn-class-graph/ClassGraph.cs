namespace SpecChat.RoslynGraph;

public sealed record SourcePoint(string Path, int Line, int Column);

public sealed record TypeNode(string Id, string Name, string Kind, IReadOnlyList<SourcePoint> Declarations);

public sealed record TypeEdge(string From, string To, string Kind, IReadOnlyList<SourcePoint> Evidence);

public sealed record MethodNode(string Id, string Name, string ShortName, IReadOnlyList<SourcePoint> Declarations);

public sealed record CallEdge(string From, string To, IReadOnlyList<SourcePoint> Evidence);

public sealed record GraphDiagnostic(string Id, string Severity, string Message, SourcePoint? Source);

public sealed record ClassGraph(int SchemaVersion, string Project, bool IsPartial,
    IReadOnlyList<TypeNode> Nodes, IReadOnlyList<TypeEdge> Edges, IReadOnlyList<GraphDiagnostic> Diagnostics,
    IReadOnlyList<MethodNode> Methods, IReadOnlyList<CallEdge> Calls)
{
    public IReadOnlyList<string>? ProjectReferences { get; init; }
}
