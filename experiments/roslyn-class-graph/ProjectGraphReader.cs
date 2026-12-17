using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis.MSBuild;

namespace SpecChat.RoslynGraph;

internal static class ProjectGraphReader
{
    public static async Task<ClassGraph> ReadAsync(string projectPath)
    {
        using var workspace = MSBuildWorkspace.Create();
        var project = await workspace.OpenProjectAsync(projectPath);
        if (await project.GetCompilationAsync() is not CSharpCompilation compilation)
        {
            throw new InvalidOperationException($"Could not load a C# compilation for '{projectPath}'.");
        }

        var trees = new List<SyntaxTree>();
        foreach (var document in project.Documents)
        {
            if (await document.GetSyntaxTreeAsync() is not { } tree)
            {
                throw new InvalidOperationException($"Could not load the syntax tree for '{document.FilePath ?? document.Name}'.");
            }
            trees.Add(tree);
        }

        var references = project.ProjectReferences.Select(reference =>
            workspace.CurrentSolution.GetProject(reference.ProjectId)?.Name ??
            throw new InvalidOperationException($"Could not resolve project reference '{reference.ProjectId}'."))
            .Distinct(StringComparer.Ordinal).Order(StringComparer.Ordinal).ToArray();
        return ClassGraphExtractor.Extract(compilation, trees, projectPath,
            workspace.Diagnostics.Select(d => new GraphDiagnostic("MSBUILD",
                d.Kind == WorkspaceDiagnosticKind.Failure ? "error" : "warning", d.Message, null)))
            with { ProjectReferences = references };
    }
}
