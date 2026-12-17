using System.Reflection;
using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.RegularExpressions;
using SpecChat.Language.Ast;

namespace SpecChat.Language;

/// <summary>
/// Loads a manifest and its inventoried specifications into a portable,
/// read-only collection snapshot.
/// </summary>
public sealed class SpecCollectionReader
{
    private static readonly Regex MarkdownLinkPattern = new(
        @"\[[^\]]+\]\((?<target><[^>]+>|[^)\s]+)(?:\s+[^)]*)?\)",
        RegexOptions.CultureInvariant);

    private static readonly JsonSerializerOptions DetailSerializerOptions = CreateDetailSerializerOptions();

    public SpecCollectionSnapshot Load(string repositoryRoot, string manifestRelativePath)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(repositoryRoot);
        ArgumentException.ThrowIfNullOrWhiteSpace(manifestRelativePath);

        string repositoryFullPath = Path.GetFullPath(repositoryRoot);
        if (!Directory.Exists(repositoryFullPath))
            throw new DirectoryNotFoundException($"Repository root '{repositoryRoot}' does not exist.");
        string rootPath = ResolvePhysicalPath(repositoryFullPath);

        string? manifestFullPath = ResolveWithinRoot(rootPath, rootPath, manifestRelativePath);
        if (manifestFullPath is null)
            throw new ArgumentException("Manifest path must be relative to and contained by the repository root.", nameof(manifestRelativePath));

        string manifestPath = ToRepositoryPath(rootPath, manifestFullPath);
        string manifestMarkdown = File.ReadAllText(manifestFullPath);
        DiagnosticBag manifestDiagnosticBag = new();
        ManifestDocument parsedManifest = new ManifestParser(manifestDiagnosticBag).Parse(manifestMarkdown, manifestPath);
        string manifestDirectory = Path.GetDirectoryName(manifestFullPath)!;

        List<ResolvedInventoryEntry> resolvedEntries = [];
        List<SpecCollectionInventoryEntry> inventory = [];
        foreach (SpecEntry entry in parsedManifest.Inventory)
        {
            string? fullPath = ResolveWithinRoot(rootPath, manifestDirectory, entry.Filename);
            string? relativePath = fullPath is null ? null : ToRepositoryPath(rootPath, fullPath);
            List<SpecCollectionDiagnostic> entryDiagnostics = [];
            int? tier = ParseTier(entry.Tier);

            if (tier is null && !string.IsNullOrWhiteSpace(entry.Tier) && entry.Tier != "--")
            {
                entryDiagnostics.Add(CreateDiagnostic(
                    DiagnosticSeverity.Warning,
                    $"Spec '{entry.Filename}' has an invalid execution tier '{entry.Tier}'.",
                    manifestPath,
                    0,
                    0));
            }

            if (fullPath is null)
            {
                entryDiagnostics.Add(CreateDiagnostic(
                    DiagnosticSeverity.Error,
                    $"Spec path '{entry.Filename}' is not a valid path within the repository root.",
                    manifestPath,
                    0,
                    0));
            }

            IReadOnlyList<string> dependencies = ResolveDependencies(
                entry.Dependencies,
                rootPath,
                manifestDirectory,
                manifestPath,
                entry.Filename,
                entryDiagnostics);

            inventory.Add(new SpecCollectionInventoryEntry(
                relativePath,
                entry.Type,
                entry.State,
                tier,
                dependencies));
            resolvedEntries.Add(new ResolvedInventoryEntry(
                entry,
                relativePath,
                fullPath,
                entryDiagnostics));
        }

        List<LoadedDocument> loadedDocuments = [];
        foreach (ResolvedInventoryEntry entry in resolvedEntries)
            loadedDocuments.Add(LoadDocument(entry));

        HashSet<string> collectionPaths = new(
            loadedDocuments
                .Where(document => document.Snapshot.Path is not null)
                .Select(document => document.Snapshot.Path!),
            PathComparer);
        List<SpecCollectionReference> references = [];

        foreach (LoadedDocument document in loadedDocuments)
        {
            if (document.Markdown is null || document.FullPath is null || document.Snapshot.Path is null)
                continue;

            List<SpecCollectionDiagnostic> diagnostics = [.. document.Snapshot.Diagnostics];
            ScanMarkdownReferences(
                document.Markdown,
                document.Snapshot.Path,
                document.FullPath,
                rootPath,
                collectionPaths,
                references,
                diagnostics);
            document.Snapshot = document.Snapshot with { Diagnostics = diagnostics };
        }

        SpecCollectionManifest manifest = new(
            manifestPath,
            parsedManifest.System,
            ResolveManifestMetadataPath(rootPath, manifestDirectory, parsedManifest.BaseSpec),
            parsedManifest.Target,
            parsedManifest.SpecCount,
            parsedManifest.LifecycleStates
                .Select(state => new SpecCollectionLifecycleState(state.Name, state.Meaning, state.TrackedBy))
                .ToList(),
            inventory,
            ResolveExecutionOrder(parsedManifest.ExecutionOrder, resolvedEntries, rootPath, manifestDirectory),
            manifestDiagnosticBag.Diagnostics.Select(ToCollectionDiagnostic).ToList());

        return new SpecCollectionSnapshot(
            1,
            manifest,
            loadedDocuments.Select(document => document.Snapshot).ToList(),
            references);
    }

    private static LoadedDocument LoadDocument(ResolvedInventoryEntry entry)
    {
        if (entry.FullPath is null)
        {
            return new LoadedDocument(
                new SpecCollectionDocument(
                    null,
                    SpecCollectionAvailability.InvalidPath,
                    SpecCollectionParseStatus.NotAttempted,
                    entry.Diagnostics,
                    []),
                null,
                null);
        }

        string path = entry.RelativePath!;
        string markdown;
        try
        {
            markdown = File.ReadAllText(entry.FullPath);
        }
        catch (FileNotFoundException)
        {
            List<SpecCollectionDiagnostic> diagnostics = [.. entry.Diagnostics,
                CreateDiagnostic(DiagnosticSeverity.Error, $"Specification '{path}' was not found.", path, 0, 0)];
            return new LoadedDocument(
                new SpecCollectionDocument(
                    path,
                    SpecCollectionAvailability.Missing,
                    SpecCollectionParseStatus.NotAttempted,
                    diagnostics,
                    []),
                null,
                null);
        }
        catch (DirectoryNotFoundException)
        {
            List<SpecCollectionDiagnostic> diagnostics = [.. entry.Diagnostics,
                CreateDiagnostic(DiagnosticSeverity.Error, $"Specification '{path}' was not found.", path, 0, 0)];
            return new LoadedDocument(
                new SpecCollectionDocument(
                    path,
                    SpecCollectionAvailability.Missing,
                    SpecCollectionParseStatus.NotAttempted,
                    diagnostics,
                    []),
                null,
                null);
        }
        catch (IOException error)
        {
            List<SpecCollectionDiagnostic> diagnostics = [.. entry.Diagnostics,
                CreateDiagnostic(DiagnosticSeverity.Error, $"Specification '{path}' could not be read: {error.Message}", path, 0, 0)];
            return new LoadedDocument(
                new SpecCollectionDocument(
                    path,
                    SpecCollectionAvailability.Unreadable,
                    SpecCollectionParseStatus.NotAttempted,
                    diagnostics,
                    []),
                null,
                null);
        }
        catch (UnauthorizedAccessException error)
        {
            List<SpecCollectionDiagnostic> diagnostics = [.. entry.Diagnostics,
                CreateDiagnostic(DiagnosticSeverity.Error, $"Specification '{path}' could not be read: {error.Message}", path, 0, 0)];
            return new LoadedDocument(
                new SpecCollectionDocument(
                    path,
                    SpecCollectionAvailability.Unreadable,
                    SpecCollectionParseStatus.NotAttempted,
                    diagnostics,
                    []),
                null,
                null);
        }

        DiagnosticBag diagnosticsBag = new();
        SpecBlockExtractor extractor = new();
        List<SpecBlock> blocks = extractor.Extract(markdown, path, diagnosticsBag);
        List<TopLevelDecl> declarations = [];

        foreach (SpecBlock block in blocks)
        {
            Lexer lexer = new(block.Content, path, block.StartLine, diagnosticsBag);
            Parser parser = new(lexer.Tokenize(), path, diagnosticsBag);
            declarations.AddRange(parser.Parse().Declarations);
        }

        new SemanticAnalyzer(diagnosticsBag).Analyze(
            new SpecDocument(declarations, new SourceLocation(path, 1, 1, 0)));

        List<SpecCollectionDiagnostic> collectionDiagnostics =
            [.. entry.Diagnostics, .. diagnosticsBag.Diagnostics.Select(ToCollectionDiagnostic)];
        SpecCollectionParseStatus parseStatus = diagnosticsBag.HasErrors
            ? declarations.Count == 0 ? SpecCollectionParseStatus.Failed : SpecCollectionParseStatus.Partial
            : SpecCollectionParseStatus.Complete;
        List<SpecCollectionDeclaration> snapshotDeclarations = [];
        Dictionary<string, int> idCounts = new(StringComparer.Ordinal);
        foreach (TopLevelDecl declaration in declarations)
            snapshotDeclarations.Add(CreateDeclaration(declaration, path, idCounts));

        return new LoadedDocument(
            new SpecCollectionDocument(
                path,
                SpecCollectionAvailability.Available,
                parseStatus,
                collectionDiagnostics,
                snapshotDeclarations),
            markdown,
            entry.FullPath);
    }

    private static SpecCollectionDeclaration CreateDeclaration(
        AstNode node,
        string documentPath,
        Dictionary<string, int> idCounts)
    {
        string kind = GetKind(node);
        string? name = GetName(node);
        SourceLocation location = node.Location;
        string identity = $"{documentPath}#{kind}:{name ?? location.Line.ToString(System.Globalization.CultureInfo.InvariantCulture)}";
        idCounts.TryGetValue(identity, out int occurrence);
        idCounts[identity] = occurrence + 1;
        string id = occurrence == 0 ? identity : $"{identity}@{location.Line}:{location.Column}:{occurrence + 1}";

        SortedDictionary<string, JsonElement> details = [];
        foreach (PropertyInfo property in GetProperties(node.GetType()))
        {
            if (property.Name == nameof(AstNode.Location) ||
                IsChildNodeProperty(property.PropertyType) ||
                IsNameProperty(property.Name))
                continue;

            if (node is ComponentDecl && property.Name == nameof(ComponentDecl.Disposition))
                continue;

            object? value = property.GetValue(node);
            string key = node is ComponentDecl && property.Name == nameof(ComponentDecl.Kind)
                ? "componentKind"
                : ToCamelCase(property.Name);
            details[key] = value is null
                ? JsonSerializer.SerializeToElement<object?>(null, DetailSerializerOptions)
                : JsonSerializer.SerializeToElement(value, value.GetType(), DetailSerializerOptions);
        }

        List<SpecCollectionDeclaration> members = GetChildNodes(node)
            .Select(child => CreateDeclaration(child, documentPath, idCounts))
            .ToList();

        return new SpecCollectionDeclaration(
            id,
            kind,
            name,
            new SpecCollectionSource(documentPath, location.Line, location.Column),
            details,
            members);
    }

    private static IReadOnlyList<string> ResolveDependencies(
        string dependencies,
        string rootPath,
        string manifestDirectory,
        string manifestPath,
        string entryFilename,
        List<SpecCollectionDiagnostic> diagnostics)
    {
        if (string.IsNullOrWhiteSpace(dependencies) ||
            string.Equals(dependencies.Trim(), "None", StringComparison.OrdinalIgnoreCase))
            return [];

        List<string> resolved = [];
        foreach (string dependency in dependencies.Split(',', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries))
        {
            string name = RemoveParentheticalNote(dependency);
            string? fullPath = ResolveWithinRoot(rootPath, manifestDirectory, name);
            if (fullPath is null)
            {
                diagnostics.Add(CreateDiagnostic(
                    DiagnosticSeverity.Warning,
                    $"Dependency '{name}' for spec '{entryFilename}' is not a valid path within the repository root.",
                    manifestPath,
                    0,
                    0));
                continue;
            }

            resolved.Add(ToRepositoryPath(rootPath, fullPath));
        }

        return resolved;
    }

    private static List<SpecCollectionExecutionTier> ResolveExecutionOrder(
        IReadOnlyList<ExecutionTier> executionOrder,
        IReadOnlyList<ResolvedInventoryEntry> entries,
        string rootPath,
        string manifestDirectory)
    {
        Dictionary<string, string?> pathsByFilename = new(StringComparer.OrdinalIgnoreCase);
        foreach (ResolvedInventoryEntry entry in entries)
        {
            if (!pathsByFilename.ContainsKey(entry.Entry.Filename))
                pathsByFilename.Add(entry.Entry.Filename, entry.RelativePath);
        }

        List<SpecCollectionExecutionTier> tiers = [];
        foreach (ExecutionTier tier in executionOrder)
        {
            List<string?> documents = [];
            foreach (string filename in tier.Specs)
            {
                if (pathsByFilename.TryGetValue(filename, out string? path))
                {
                    documents.Add(path);
                    continue;
                }

                string? fullPath = ResolveWithinRoot(rootPath, manifestDirectory, filename);
                documents.Add(fullPath is null ? null : ToRepositoryPath(rootPath, fullPath));
            }

            tiers.Add(new SpecCollectionExecutionTier(tier.TierNumber, tier.Description, documents));
        }

        return tiers;
    }

    private static string? ResolveManifestMetadataPath(
        string rootPath,
        string manifestDirectory,
        string baseSpec)
    {
        if (string.IsNullOrWhiteSpace(baseSpec))
            return null;

        string? fullPath = ResolveWithinRoot(rootPath, manifestDirectory, baseSpec);
        return fullPath is null ? null : ToRepositoryPath(rootPath, fullPath);
    }

    private static void ScanMarkdownReferences(
        string markdown,
        string sourcePath,
        string sourceFullPath,
        string rootPath,
        HashSet<string> collectionPaths,
        List<SpecCollectionReference> references,
        List<SpecCollectionDiagnostic> diagnostics)
    {
        string[] lines = markdown.Split('\n');
        char activeFence = '\0';
        int fenceLength = 0;

        for (int lineIndex = 0; lineIndex < lines.Length; lineIndex++)
        {
            string line = lines[lineIndex].TrimEnd('\r');
            string trimmed = line.TrimStart();
            if (TryReadFence(trimmed, out char fence, out int length))
            {
                if (activeFence == '\0')
                {
                    activeFence = fence;
                    fenceLength = length;
                }
                else if (activeFence == fence && length >= fenceLength)
                {
                    activeFence = '\0';
                    fenceLength = 0;
                }

                continue;
            }

            if (activeFence != '\0')
                continue;

            foreach (Match match in MarkdownLinkPattern.Matches(line))
            {
                string target = match.Groups["target"].Value.Trim('<', '>');
                if (target.Length == 0 || Uri.TryCreate(target, UriKind.Absolute, out _))
                    continue;

                int fragmentIndex = target.IndexOf('#');
                string targetPath = fragmentIndex >= 0 ? target[..fragmentIndex] : target;
                string? fragment = fragmentIndex >= 0 ? target[(fragmentIndex + 1)..] : null;
                int queryIndex = targetPath.IndexOf('?');
                if (queryIndex >= 0)
                    targetPath = targetPath[..queryIndex];
                if (targetPath.Length == 0)
                    targetPath = sourcePath;

                if (!targetPath.EndsWith(".spec.md", StringComparison.OrdinalIgnoreCase) &&
                    !targetPath.EndsWith(".manifest.md", StringComparison.OrdinalIgnoreCase))
                    continue;

                string? targetFullPath = ResolveWithinRoot(
                    rootPath,
                    Path.GetDirectoryName(sourceFullPath)!,
                    Uri.UnescapeDataString(targetPath));
                SpecCollectionSource source = new(sourcePath, lineIndex + 1, match.Index + 1);
                if (targetFullPath is null)
                {
                    diagnostics.Add(new SpecCollectionDiagnostic(
                        "warning",
                        "Markdown reference target is outside the repository root and was not resolved.",
                        source));
                    continue;
                }

                string normalizedTargetPath = ToRepositoryPath(rootPath, targetFullPath);
                bool inCollection = collectionPaths.Contains(normalizedTargetPath);
                bool exists = File.Exists(targetFullPath);
                SpecCollectionTargetStatus targetStatus = inCollection && exists
                    ? SpecCollectionTargetStatus.InCollection
                    : exists
                        ? SpecCollectionTargetStatus.OutsideCollection
                        : SpecCollectionTargetStatus.Missing;

                references.Add(new SpecCollectionReference(
                    "markdownLink",
                    source,
                    normalizedTargetPath,
                    string.IsNullOrEmpty(fragment) ? null : Uri.UnescapeDataString(fragment),
                    targetStatus,
                    "unverified"));
            }
        }
    }

    private static bool TryReadFence(string line, out char fence, out int length)
    {
        fence = '\0';
        length = 0;
        if (line.Length < 3 || (line[0] != '`' && line[0] != '~'))
            return false;

        char candidate = line[0];
        int count = 0;
        while (count < line.Length && line[count] == candidate)
            count++;

        if (count < 3)
            return false;

        fence = candidate;
        length = count;
        return true;
    }

    private static string RemoveParentheticalNote(string value)
    {
        int noteStart = value.IndexOf(" (", StringComparison.Ordinal);
        return noteStart >= 0 ? value[..noteStart].Trim() : value.Trim();
    }

    private static int? ParseTier(string value) =>
        int.TryParse(value, System.Globalization.NumberStyles.Integer,
            System.Globalization.CultureInfo.InvariantCulture, out int tier)
            ? tier
            : null;

    private static string? ResolveWithinRoot(string rootPath, string baseDirectory, string relativePath)
    {
        if (string.IsNullOrWhiteSpace(relativePath) || Path.IsPathRooted(relativePath))
            return null;

        try
        {
            string platformPath = relativePath
                .Replace('/', Path.DirectorySeparatorChar)
                .Replace('\\', Path.DirectorySeparatorChar);
            string fullPath = ResolvePhysicalPath(Path.GetFullPath(Path.Combine(baseDirectory, platformPath)));
            string relativeToRoot = Path.GetRelativePath(rootPath, fullPath);
            if (Path.IsPathRooted(relativeToRoot) ||
                relativeToRoot == ".." ||
                relativeToRoot.StartsWith($"..{Path.DirectorySeparatorChar}", StringComparison.Ordinal) ||
                relativeToRoot.StartsWith($"..{Path.AltDirectorySeparatorChar}", StringComparison.Ordinal))
                return null;

            return fullPath;
        }
        catch (ArgumentException)
        {
            return null;
        }
        catch (NotSupportedException)
        {
            return null;
        }
        catch (PathTooLongException)
        {
            return null;
        }
        catch (InvalidCollectionPathException)
        {
            return null;
        }
    }

    private static string ResolvePhysicalPath(string fullPath) =>
        ResolvePhysicalPath(fullPath, new HashSet<string>(PathComparer));

    private static string ResolvePhysicalPath(string fullPath, HashSet<string> visitedLinks)
    {
        fullPath = Path.GetFullPath(fullPath);
        string pathRoot = Path.GetPathRoot(fullPath)
            ?? throw new ArgumentException("Path has no root.", nameof(fullPath));
        string currentPath = pathRoot;

        foreach (string segment in fullPath[pathRoot.Length..]
            .Split([Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar], StringSplitOptions.RemoveEmptyEntries))
        {
            string candidate = Path.Combine(currentPath, segment);
            FileSystemInfo info = Directory.Exists(candidate)
                ? new DirectoryInfo(candidate)
                : new FileInfo(candidate);
            string? linkTarget = info.LinkTarget;
            if (linkTarget is null)
            {
                currentPath = candidate;
                continue;
            }

            string linkPath = Path.GetFullPath(candidate);
            if (!visitedLinks.Add(linkPath))
                throw new InvalidCollectionPathException($"Symbolic link cycle detected at '{linkPath}'.");

            string targetPath = Path.IsPathRooted(linkTarget)
                ? linkTarget
                : Path.Combine(Path.GetDirectoryName(candidate)!, linkTarget);
            currentPath = ResolvePhysicalPath(targetPath, visitedLinks);
        }

        return Path.GetFullPath(currentPath);
    }

    private static string ToRepositoryPath(string rootPath, string fullPath) =>
        Path.GetRelativePath(rootPath, fullPath).Replace('\\', '/');

    private static PropertyInfo[] GetProperties(Type type) =>
        type.GetProperties(BindingFlags.Instance | BindingFlags.Public)
            .OrderBy(property => property.MetadataToken)
            .ToArray();

    private static IEnumerable<AstNode> GetChildNodes(AstNode node)
    {
        if (node is SystemDecl system)
        {
            foreach (ComponentDecl component in system.Components)
                yield return component;
            yield break;
        }

        foreach (PropertyInfo property in GetProperties(node.GetType()))
        {
            object? value = property.GetValue(node);
            if (value is AstNode child)
            {
                yield return child;
            }
            else if (value is IEnumerable<AstNode> children)
            {
                foreach (AstNode childNode in children)
                    yield return childNode;
            }
        }
    }

    private static bool IsChildNodeProperty(Type propertyType)
    {
        if (typeof(AstNode).IsAssignableFrom(propertyType))
            return true;

        return propertyType.GetInterfaces()
            .Append(propertyType)
            .Where(type => type.IsGenericType)
            .Select(type => type.GetGenericArguments())
            .Any(arguments => arguments.Length == 1 && typeof(AstNode).IsAssignableFrom(arguments[0]));
    }

    private static bool IsNameProperty(string name) =>
        name is "Name" or "RefinedName" or "FieldName" or "OriginalEntity" or "LayerName";

    private static string GetKind(AstNode node)
    {
        if (node is ComponentDecl component)
            return component.Disposition == ComponentDisposition.Authored
                ? "authoredComponent"
                : "consumedComponent";

        string typeName = node.GetType().Name;
        if (typeName.EndsWith("Decl", StringComparison.Ordinal))
            typeName = typeName[..^4];
        return ToCamelCase(typeName);
    }

    private static string? GetName(AstNode node)
    {
        string[] preferred = ["Name", "RefinedName", "FieldName", "LayerName", "OriginalEntity"];
        foreach (string propertyName in preferred)
        {
            PropertyInfo? property = node.GetType().GetProperty(propertyName);
            if (property?.GetValue(node) is string name && !string.IsNullOrWhiteSpace(name))
                return name;
        }

        if (node is TopologyRule rule)
            return $"{rule.Source} -> {rule.Target}";
        if (node is TraceMapping mapping)
            return mapping.Source;
        if (node is ContractClause clause)
            return ToCamelCase(clause.Kind.ToString());
        if (node is RationaleDecl)
            return "rationale";

        return node.GetType().Name;
    }

    private static string ToCamelCase(string value) =>
        value.Length == 0 ? value : char.ToLowerInvariant(value[0]) + value[1..];

    private static SpecCollectionDiagnostic ToCollectionDiagnostic(Diagnostic diagnostic)
    {
        SpecCollectionSource? source = diagnostic.Location.Line > 0 && diagnostic.Location.Column > 0
            ? new SpecCollectionSource(
                NormalizeDiagnosticPath(diagnostic.Location.FilePath),
                diagnostic.Location.Line,
                diagnostic.Location.Column)
            : null;
        return new SpecCollectionDiagnostic(ToCamelCase(diagnostic.Severity.ToString()), diagnostic.Message, source);
    }

    private static string NormalizeDiagnosticPath(string path) => path.Replace('\\', '/');

    private static SpecCollectionDiagnostic CreateDiagnostic(
        DiagnosticSeverity severity,
        string message,
        string path,
        int line,
        int column) =>
        new(
            ToCamelCase(severity.ToString()),
            message,
            line > 0 && column > 0 ? new SpecCollectionSource(NormalizeDiagnosticPath(path), line, column) : null);

    private static JsonSerializerOptions CreateDetailSerializerOptions()
    {
        JsonSerializerOptions options = new()
        {
            PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        };
        options.Converters.Add(new JsonStringEnumConverter(JsonNamingPolicy.CamelCase));
        return options;
    }

    private static StringComparer PathComparer =>
        OperatingSystem.IsWindows() ? StringComparer.OrdinalIgnoreCase : StringComparer.Ordinal;

    private sealed record ResolvedInventoryEntry(
        SpecEntry Entry,
        string? RelativePath,
        string? FullPath,
        IReadOnlyList<SpecCollectionDiagnostic> Diagnostics);

    private sealed class InvalidCollectionPathException(string message) : IOException(message)
    {
    }

    private sealed class LoadedDocument(
        SpecCollectionDocument snapshot,
        string? markdown,
        string? fullPath)
    {
        public SpecCollectionDocument Snapshot { get; set; } = snapshot;
        public string? Markdown { get; } = markdown;
        public string? FullPath { get; } = fullPath;
    }
}
