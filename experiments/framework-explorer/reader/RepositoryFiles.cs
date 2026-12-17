namespace SpecChat.VisualExplorer;

/// <summary>Bounded read-only access to repository Markdown for source display.</summary>
public sealed class RepositoryFiles(string root)
{
    public string Root { get; } = Path.GetFullPath(root);
    public const int MaxBytes = 2 * 1024 * 1024;

    public string Resolve(string relative)
    {
        if (string.IsNullOrWhiteSpace(relative) || Path.IsPathRooted(relative))
            throw new ArgumentException("Select a repository-relative document path.");
        string full = Path.GetFullPath(Path.Combine(Root, relative));
        StringComparison comparison = OperatingSystem.IsWindows()
            ? StringComparison.OrdinalIgnoreCase
            : StringComparison.Ordinal;
        if (!full.StartsWith(
            Root.TrimEnd(Path.DirectorySeparatorChar) + Path.DirectorySeparatorChar,
            comparison))
            throw new ArgumentException("The path leaves the selected repository.");

        if (!full.EndsWith(".spec.md", comparison) &&
            !full.EndsWith(".manifest.md", comparison))
            throw new ArgumentException("Only .spec.md and .manifest.md documents are supported.");

        string current = Root;
        foreach (string part in Path.GetRelativePath(Root, full).Split(Path.DirectorySeparatorChar))
        {
            if (part.StartsWith('.') || part is "bin" or "obj" or "node_modules" or "artifacts")
                throw new ArgumentException("This directory is outside the specification catalog.");
            current = Path.Combine(current, part);
            if ((File.Exists(current) || Directory.Exists(current)) &&
                (File.GetAttributes(current) & FileAttributes.ReparsePoint) != 0)
                throw new ArgumentException("Symbolic links and junctions are not followed.");
        }

        return full;
    }

    public string Read(string relative)
    {
        using FileStream stream = new(Resolve(relative), FileMode.Open, FileAccess.Read, FileShare.Read);
        if (stream.Length > MaxBytes)
            throw new ArgumentException("Document exceeds the 2 MiB limit.");
        using StreamReader reader = new(stream);
        return reader.ReadToEnd();
    }

    public List<string> Catalog()
    {
        List<string> result = [];
        Visit(Root);
        return result.Order(StringComparer.Ordinal).ToList();

        void Visit(string directory)
        {
            foreach (string file in Directory.EnumerateFiles(directory, "*.md"))
            {
                if (!file.EndsWith(".spec.md", StringComparison.OrdinalIgnoreCase) &&
                    !file.EndsWith(".manifest.md", StringComparison.OrdinalIgnoreCase))
                    continue;
                if ((File.GetAttributes(file) & FileAttributes.ReparsePoint) == 0)
                    result.Add(Path.GetRelativePath(Root, file).Replace('\\', '/'));
            }

            foreach (string child in Directory.EnumerateDirectories(directory))
            {
                string name = Path.GetFileName(child);
                if (name.StartsWith('.') ||
                    name is "bin" or "obj" or "node_modules" or "artifacts" ||
                    (File.GetAttributes(child) & FileAttributes.ReparsePoint) != 0)
                    continue;
                Visit(child);
            }
        }
    }
}
