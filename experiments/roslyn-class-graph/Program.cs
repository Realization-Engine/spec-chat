using System.Text.Json;
using Microsoft.Build.Locator;
using SpecChat.RoslynGraph;

if (args.Length != 1 || !string.Equals(Path.GetExtension(args[0]), ".csproj", StringComparison.OrdinalIgnoreCase))
{
    Console.Error.WriteLine("Usage: SpecChat.RoslynGraph <path-to-csharp.csproj>");
    return 2;
}

try
{
    var projectPath = Path.GetFullPath(args[0]);
    if (!File.Exists(projectPath))
    {
        throw new FileNotFoundException($"Project not found or inaccessible: '{projectPath}'.", projectPath);
    }

    MSBuildLocator.RegisterDefaults();
    var graph = await ProjectGraphReader.ReadAsync(projectPath);
    Console.WriteLine(JsonSerializer.Serialize(graph, new JsonSerializerOptions(JsonSerializerDefaults.Web)
    {
        WriteIndented = true
    }));
    return graph.IsPartial ? 1 : 0;
}
catch (Exception error) when (error is IOException or UnauthorizedAccessException or InvalidOperationException or ArgumentException)
{
    Console.Error.WriteLine(error.Message);
    return 1;
}
