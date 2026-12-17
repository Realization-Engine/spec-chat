using System.Text.Json;
using System.Text.Json.Serialization;

namespace SpecChat.Language;

public enum SpecCollectionAvailability
{
    Available,
    Missing,
    Unreadable,
    InvalidPath,
}

public enum SpecCollectionParseStatus
{
    Complete,
    Partial,
    Failed,
    NotAttempted,
}

public enum SpecCollectionTargetStatus
{
    InCollection,
    Missing,
    OutsideCollection,
}

public sealed record SpecCollectionSnapshot(
    int SchemaVersion,
    SpecCollectionManifest Manifest,
    IReadOnlyList<SpecCollectionDocument> Documents,
    IReadOnlyList<SpecCollectionReference> References);

public sealed record SpecCollectionManifest(
    string Path,
    string System,
    string? BaseSpec,
    string Target,
    int DeclaredSpecCount,
    IReadOnlyList<SpecCollectionLifecycleState> LifecycleStates,
    IReadOnlyList<SpecCollectionInventoryEntry> Inventory,
    IReadOnlyList<SpecCollectionExecutionTier> ExecutionOrder,
    IReadOnlyList<SpecCollectionDiagnostic> Diagnostics);

public sealed record SpecCollectionLifecycleState(
    string Name,
    string Meaning,
    string TrackedBy);

public sealed record SpecCollectionInventoryEntry(
    string? Path,
    string Type,
    string State,
    int? Tier,
    IReadOnlyList<string> Dependencies);

public sealed record SpecCollectionExecutionTier(
    int Tier,
    string Description,
    IReadOnlyList<string?> Documents);

public sealed record SpecCollectionDocument(
    string? Path,
    SpecCollectionAvailability Availability,
    SpecCollectionParseStatus ParseStatus,
    IReadOnlyList<SpecCollectionDiagnostic> Diagnostics,
    IReadOnlyList<SpecCollectionDeclaration> Declarations);

public sealed record SpecCollectionDeclaration(
    string Id,
    string Kind,
    string? Name,
    SpecCollectionSource Source,
    IReadOnlyDictionary<string, JsonElement> Details,
    IReadOnlyList<SpecCollectionDeclaration> Members);

public sealed record SpecCollectionReference(
    string Kind,
    SpecCollectionSource Source,
    string? TargetPath,
    string? TargetFragment,
    SpecCollectionTargetStatus TargetStatus,
    string Verification);

public sealed record SpecCollectionSource(
    string Path,
    int Line,
    int Column);

public sealed record SpecCollectionDiagnostic(
    string Severity,
    string Message,
    SpecCollectionSource? Source);

public static class SpecCollectionJson
{
    private static readonly JsonSerializerOptions SerializerOptions = CreateOptions();

    public static string Serialize(SpecCollectionSnapshot collection)
    {
        ArgumentNullException.ThrowIfNull(collection);
        if (collection.SchemaVersion < 1)
            throw new ArgumentOutOfRangeException(nameof(collection), "SchemaVersion must be positive.");

        return JsonSerializer.Serialize(collection, SerializerOptions);
    }

    private static JsonSerializerOptions CreateOptions()
    {
        JsonSerializerOptions options = new()
        {
            PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
            WriteIndented = true,
        };
        options.Converters.Add(new JsonStringEnumConverter(JsonNamingPolicy.CamelCase));
        return options;
    }
}
