using System.Globalization;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.CSharp.Syntax;

namespace SpecChat.RoslynGraph;

public static class ClassGraphExtractor
{
    public static ClassGraph Extract(CSharpCompilation compilation, IEnumerable<SyntaxTree> documents,
        string projectPath, IEnumerable<GraphDiagnostic> loadDiagnostics)
    {
        var root = Path.GetDirectoryName(Path.GetFullPath(projectPath))!;
        var declarations = new Dictionary<INamedTypeSymbol, List<SourcePoint>>(SymbolEqualityComparer.Default);
        var references = new Dictionary<(string From, string To, string Kind), List<SourcePoint>>();
        var types = new List<(INamedTypeSymbol Symbol, TypeDeclarationSyntax Declaration, SemanticModel Model)>();
        var methods = new List<(IMethodSymbol Symbol, MethodDeclarationSyntax Declaration, SemanticModel Model)>();

        foreach (var tree in documents)
        {
            var model = compilation.GetSemanticModel(tree);
            foreach (var node in tree.GetRoot().DescendantNodes())
            {
                if (node is MethodDeclarationSyntax method && model.GetDeclaredSymbol(method) is { } member)
                {
                    methods.Add((Definition(member), method, model));
                }

                if (node is not TypeDeclarationSyntax declaration ||
                    model.GetDeclaredSymbol(declaration) is not { TypeKind: TypeKind.Class or TypeKind.Interface } symbol)
                {
                    continue;
                }

                types.Add((symbol, declaration, model));
                if (!declarations.TryGetValue(symbol, out var locations))
                {
                    declarations.Add(symbol, locations = []);
                }
                locations.Add(Point(declaration.Identifier.GetLocation(), root));
            }
        }

        var nodes = new Dictionary<INamedTypeSymbol, TypeNode>(SymbolEqualityComparer.Default);
        foreach (var (symbol, locations) in declarations)
        {
            var ordered = InSourceOrder(locations);
            nodes.Add(symbol, new(SymbolId(symbol, ordered[0]), symbol.ToDisplayString(SymbolDisplayFormat.CSharpErrorMessageFormat),
                symbol.TypeKind == TypeKind.Class ? "class" : "interface", ordered));
        }

        foreach (var (symbol, declaration, model) in types)
        {
            foreach (var baseType in declaration.BaseList?.Types ?? default)
            {
                if (model.GetTypeInfo(baseType.Type).Type is not INamedTypeSymbol target ||
                    !nodes.TryGetValue(target.OriginalDefinition, out var targetNode))
                {
                    continue;
                }

                string kind;
                if (SymbolEqualityComparer.Default.Equals(symbol.BaseType, target))
                {
                    kind = "inherits";
                }
                else if (symbol.Interfaces.Contains(target, SymbolEqualityComparer.Default))
                {
                    kind = symbol.TypeKind == TypeKind.Interface ? "inherits" : "implements";
                }
                else
                {
                    continue;
                }

                var key = (nodes[symbol].Id, targetNode.Id, kind);
                if (!references.TryGetValue(key, out var evidence))
                {
                    references.Add(key, evidence = []);
                }
                evidence.Add(Point(baseType.Type.GetLocation(), root));
            }
        }

        var loads = loadDiagnostics.ToArray();
        var diagnostics = loads.Concat(compilation.GetDiagnostics()
            .Where(d => d.Severity is DiagnosticSeverity.Error or DiagnosticSeverity.Warning)
            .Select(d => new GraphDiagnostic(d.Id, d.Severity == DiagnosticSeverity.Error ? "error" : "warning",
                d.GetMessage(CultureInfo.InvariantCulture), d.Location.IsInSource ? Point(d.Location, root) : null)))
            .OrderBy(d => d.Source?.Path, StringComparer.Ordinal).ThenBy(d => d.Source?.Line).ThenBy(d => d.Source?.Column)
            .ThenBy(d => d.Id, StringComparer.Ordinal).ThenBy(d => d.Message, StringComparer.Ordinal)
            .ToArray();

        var (methodNodes, calls) = ExtractCalls(methods, root);
        return new(2, Path.GetFileName(projectPath), loads.Length != 0 || diagnostics.Any(d => d.Severity == "error"),
            nodes.Values.OrderBy(n => n.Id, StringComparer.Ordinal).ToArray(),
            references.Select(r => new TypeEdge(r.Key.From, r.Key.To, r.Key.Kind, InSourceOrder(r.Value)))
                .OrderBy(e => e.From, StringComparer.Ordinal).ThenBy(e => e.To, StringComparer.Ordinal)
                .ThenBy(e => e.Kind, StringComparer.Ordinal).ToArray(),
            diagnostics, methodNodes, calls);
    }

    private static (MethodNode[] Methods, CallEdge[] Calls) ExtractCalls(
        List<(IMethodSymbol Symbol, MethodDeclarationSyntax Declaration, SemanticModel Model)> methods, string root)
    {
        var nodes = new Dictionary<IMethodSymbol, MethodNode>(SymbolEqualityComparer.Default);
        IEqualityComparer<IMethodSymbol> comparer = SymbolEqualityComparer.Default;
        var declarations = new List<(IMethodSymbol Symbol, string Id, SourcePoint[] Points)>();
        foreach (var group in methods.GroupBy(m => m.Symbol, comparer))
        {
            var points = InSourceOrder(group.Select(m => Point(m.Declaration.Identifier.GetLocation(), root)));
            declarations.Add((group.Key, SymbolId(group.Key, points[0]), points));
        }

        foreach (var group in declarations.GroupBy(d => d.Id, StringComparer.Ordinal))
        {
            // Compiler errors can leave distinct declarations with the same documentation ID.
            var duplicate = group.Skip(1).Any();
            foreach (var (symbol, id, points) in group)
            {
                var location = points[0];
                var nodeId = duplicate ? FormattableString.Invariant($"{id}@{location.Path}:{location.Line}:{location.Column}") : id;
                nodes.Add(symbol, new(nodeId, symbol.ToDisplayString(SymbolDisplayFormat.CSharpErrorMessageFormat),
                    symbol.ToDisplayString(SymbolDisplayFormat.CSharpShortErrorMessageFormat), points));
            }
        }

        var calls = new Dictionary<(string From, string To), List<SourcePoint>>();
        foreach (var (symbol, declaration, model) in methods)
        {
            var body = (SyntaxNode?)declaration.Body ?? declaration.ExpressionBody?.Expression;
            if (body is null)
            {
                continue;
            }

            var invocations = body.DescendantNodesAndSelf(n => n is not (LocalFunctionStatementSyntax or AnonymousFunctionExpressionSyntax))
                .OfType<InvocationExpressionSyntax>();
            foreach (var invocation in invocations)
            {
                if (model.GetSymbolInfo(invocation).Symbol is not IMethodSymbol target ||
                    !nodes.TryGetValue(Definition(target), out var callee))
                {
                    continue;
                }

                var key = (nodes[symbol].Id, callee.Id);
                if (!calls.TryGetValue(key, out var evidence))
                {
                    calls.Add(key, evidence = []);
                }
                var location = invocation.Expression switch
                {
                    MemberAccessExpressionSyntax access => access.Name.Identifier.GetLocation(),
                    MemberBindingExpressionSyntax binding => binding.Name.Identifier.GetLocation(),
                    SimpleNameSyntax name => name.Identifier.GetLocation(),
                    _ => invocation.Expression.GetLocation()
                };
                evidence.Add(Point(location, root));
            }
        }

        return (nodes.Values.OrderBy(n => n.Id, StringComparer.Ordinal).ToArray(),
            calls.Select(c => new CallEdge(c.Key.From, c.Key.To, InSourceOrder(c.Value)))
                .OrderBy(c => c.From, StringComparer.Ordinal).ThenBy(c => c.To, StringComparer.Ordinal).ToArray());
    }

    private static IMethodSymbol Definition(IMethodSymbol method)
    {
        var original = (method.ReducedFrom ?? method).OriginalDefinition;
        return original.PartialDefinitionPart ?? original;
    }

    private static string SymbolId(ISymbol symbol, SourcePoint declaration)
    {
        var id = symbol.GetDocumentationCommentId()!;
        for (var containing = symbol as INamedTypeSymbol ?? symbol.ContainingType;
            containing is not null; containing = containing.ContainingType)
        {
            if (containing.IsFileLocal)
            {
                return id + "@" + declaration.Path;
            }
        }
        return id;
    }

    private static SourcePoint[] InSourceOrder(IEnumerable<SourcePoint> points) => points.Distinct()
        .OrderBy(p => p.Path, StringComparer.Ordinal).ThenBy(p => p.Line).ThenBy(p => p.Column).ToArray();

    private static SourcePoint Point(Location location, string root)
    {
        var span = location.GetLineSpan();
        var path = Path.GetRelativePath(root, span.Path).Replace('\\', '/');
        return new(path, span.StartLinePosition.Line + 1, span.StartLinePosition.Character + 1);
    }
}
