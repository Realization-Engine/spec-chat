using System.Text.Json;
using SpecChat.Language;
using SpecChat.VisualExplorer;

var files = new RepositoryFiles(args[0]);
if (args.Length is < 1 or > 2)
    throw new ArgumentException("Usage: Reader <repository-root> [manifest-relative-path].");

object result;
if (args.Length == 1)
{
    result = files.Catalog()
        .Where(path => path.EndsWith(".manifest.md", StringComparison.OrdinalIgnoreCase))
        .ToArray();
}
else
{
    SpecCollectionSnapshot snapshot = new SpecCollectionReader().Load(args[0], args[1]);
    using JsonDocument snapshotJson = JsonDocument.Parse(SpecCollectionJson.Serialize(snapshot));
    result = new
    {
        snapshot = snapshotJson.RootElement.Clone(),
        view = new CollectionAdapter(files).Open(snapshot),
    };
}
Console.OutputEncoding = new System.Text.UTF8Encoding(false);
Console.Write(JsonSerializer.Serialize(result, JsonSerializerOptions.Web));
