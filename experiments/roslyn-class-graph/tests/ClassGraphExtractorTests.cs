using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;

namespace SpecChat.RoslynGraph.Tests;

public sealed class ClassGraphExtractorTests
{
    [Fact]
    public void ExtractsDirectResolvedEdgesWithSourceEvidence()
    {
        var graph = Extract(
            ("Domain.cs", """
                namespace Domain;
                public interface IRoot;
                public interface IRepository : IRoot;
                public class Repository<T>;
                """),
            ("Other.cs", "namespace Other; public class Repository<T>;"),
            ("Model.cs", """
                using Base = Domain.Repository<int>;
                namespace Model;
                public partial class Customer : Base, Domain.IRepository;
                """),
            ("Partial.cs", "namespace Model; public partial class Customer : Domain.IRepository;"));

        Assert.False(graph.IsPartial);
        Assert.Empty(graph.Diagnostics);
        var customer = Assert.Single(graph.Nodes, n => n.Id == "T:Model.Customer");
        Assert.Equal([new("Model.cs", 3, 22), new SourcePoint("Partial.cs", 1, 39)], customer.Declarations);
        Assert.Collection(graph.Edges,
            e => AssertEdge(e, "T:Domain.IRepository", "T:Domain.IRoot", "inherits", new SourcePoint("Domain.cs", 3, 32)),
            e => AssertEdge(e, customer.Id, "T:Domain.IRepository", "implements",
                new("Model.cs", 3, 39), new("Partial.cs", 1, 50)),
            e => AssertEdge(e, customer.Id, "T:Domain.Repository`1", "inherits", new SourcePoint("Model.cs", 3, 33)));
    }

    [Fact]
    public void MarksUnresolvedBasesPartialWithoutInventingEdges()
    {
        var graph = Extract(("Broken.cs", "class Broken : Missing; class Healthy;"));

        Assert.True(graph.IsPartial);
        Assert.Empty(graph.Edges);
        Assert.Equal(["Broken", "Healthy"], graph.Nodes.Select(n => n.Name));
        var diagnostic = Assert.Single(graph.Diagnostics, d => d.Id == "CS0246");
        Assert.Equal(new("Broken.cs", 1, 16), diagnostic.Source);
    }

    [Fact]
    public void KeepsFileLocalTypesAndTheirNestedTypesDistinct()
    {
        var graph = Extract(
            ("One.cs", "file class Local { public class Nested; }"),
            ("Two.cs", "file class Local { public class Nested; }"));

        Assert.False(graph.IsPartial);
        Assert.Equal(4, graph.Nodes.Select(n => n.Id).Distinct().Count());
        Assert.Equal(["One.cs", "One.cs", "Two.cs", "Two.cs"],
            graph.Nodes.Select(n => Assert.Single(n.Declarations).Path).Order(StringComparer.Ordinal));
    }

    [Fact]
    public void ResolvesMethodOverloadsAndDistinctCallSites()
    {
        var graph = Extract(
            ("Caller.cs", """
                partial class Caller
                {
                    public void Run(Target t)
                    {
                        t.Next().Next();
                        t.Next(1);
                        t.Convert(1);
                        Finish();
                    }
                    partial void Finish();
                }
                """),
            ("Target.cs", """
                class Target
                {
                    public Target Next() => this;
                    public Target Next(int value) => this;
                }
                static class Extensions
                {
                    public static T Convert<T>(this Target target, T value) => value;
                }
                partial class Caller
                {
                    partial void Finish() { }
                }
                """));

        Assert.False(graph.IsPartial);
        Assert.Equal(2, graph.SchemaVersion);
        Assert.Equal(2, Assert.Single(graph.Methods, n => n.Id == "M:Caller.Finish").Declarations.Count);
        Assert.Equal("Target.Next(int)", Assert.Single(graph.Methods, n => n.Id == "M:Target.Next(System.Int32)").ShortName);
        Assert.All(graph.Calls, c => Assert.Equal("M:Caller.Run(Target)", c.From));
        Assert.Collection(graph.Calls,
            c => Assert.Equal("M:Caller.Finish", c.To),
            c => Assert.Equal("M:Extensions.Convert``1(Target,``0)", c.To),
            c =>
            {
                Assert.Equal("M:Target.Next", c.To);
                Assert.Equal([new SourcePoint("Caller.cs", 5, 11), new SourcePoint("Caller.cs", 5, 18)], c.Evidence);
            },
            c => Assert.Equal("M:Target.Next(System.Int32)", c.To));
    }

    [Fact]
    public void KeepsRecursionAndStaticInterfaceTargetsWithoutAttributingNestedOrUnresolvedCalls()
    {
        var graph = Extract(("Calls.cs", """
            interface IWorker { void Work(); }
            class Worker : IWorker
            {
                public void Work() { }
                public void Run(IWorker other)
                {
                    other?.Work();
                    Run(other);
                    void Local() { Work(); }
                    System.Action lambda = () => Work();
                    Local();
                    lambda();
                    string.Concat("a", "b");
                    Work(123);
                }
            }
            """));

        Assert.True(graph.IsPartial);
        Assert.Contains(graph.Diagnostics, d => d.Id == "CS1501");
        Assert.All(graph.Calls, c => Assert.Equal("M:Worker.Run(IWorker)", c.From));
        Assert.Collection(graph.Calls,
            c =>
            {
                Assert.Equal("M:IWorker.Work", c.To);
                Assert.Equal(new SourcePoint("Calls.cs", 7, 16), Assert.Single(c.Evidence));
            },
            c => Assert.Equal(c.From, c.To));
        Assert.DoesNotContain(graph.Methods, m => m.Name.EndsWith("Local()", StringComparison.Ordinal));
    }

    [Fact]
    public void KeepsDuplicateMethodDeclarationsDistinctInPartialSnapshots()
    {
        var graph = Extract(("Broken.cs", """
            class Broken
            {
                void Duplicate() => First();
                void Duplicate() => Second();
                void First() { }
                void Second() { }
            }
            """));

        Assert.True(graph.IsPartial);
        Assert.Contains(graph.Diagnostics, d => d.Id == "CS0111");
        var first = Assert.Single(graph.Methods, n => n.Declarations[0].Line == 3);
        var second = Assert.Single(graph.Methods, n => n.Declarations[0].Line == 4);
        Assert.NotEqual(first.Id, second.Id);
        Assert.Equal("M:Broken.First", Assert.Single(graph.Calls, c => c.From == first.Id).To);
        Assert.Equal("M:Broken.Second", Assert.Single(graph.Calls, c => c.From == second.Id).To);
    }

    private static void AssertEdge(TypeEdge edge, string from, string to, string kind, params SourcePoint[] evidence)
    {
        Assert.Equal(from, edge.From);
        Assert.Equal(to, edge.To);
        Assert.Equal(kind, edge.Kind);
        Assert.Equal(evidence, edge.Evidence);
    }

    private static ClassGraph Extract(params (string Path, string Source)[] files)
    {
        var root = Path.GetTempPath();
        var trees = files.Select(f => CSharpSyntaxTree.ParseText(f.Source, path: Path.Combine(root, f.Path))).ToArray();
        var compilation = CSharpCompilation.Create("Example", trees,
            [MetadataReference.CreateFromFile(typeof(object).Assembly.Location)],
            new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary));
        return ClassGraphExtractor.Extract(compilation, trees, Path.Combine(root, "Example.csproj"), []);
    }
}
