using System.Text.Json;
using SpecChat.Language;

namespace SpecChat.Language.Tests;

public sealed class SpecCollectionReaderTests
{
    [Fact]
    public void Load_PreservesManifestInventoryAndDeclarationCoordinates()
    {
        using CollectionFixture fixture = new();
        fixture.WriteManifest(
            "Shop.spec.md | Base | Draft | -- | None",
            "Shop.Domain.spec.md | Module | Draft | 1 | Shop.spec.md");
        fixture.WriteDocument("Shop.spec.md", """
            # Shop

            ```spec
            system Shop {
                target: "net10.0";
                responsibility: "Example system.";
                authored component Shop.Domain {
                    kind: library;
                    path: "src/Shop.Domain";
                    status: existing;
                    responsibility: "Owns the example domain model.";
                    contract {
                        guarantees "The module preserves its source contract.";
                    }
                }
            }
            ```
            """);
        fixture.WriteDocument("Shop.Domain.spec.md", """
            # Shop Domain

            ```spec
            system Shop.Domain {
                target: "net10.0";
                responsibility: "Example module.";
                authored component Shop.Domain {
                    kind: library;
                    path: "src/Shop.Domain";
                    status: existing;
                    responsibility: "Owns the example domain model.";
                    contract {
                        guarantees "The module preserves its source contract.";
                    }
                }
            }
            ```
            """);

        SpecCollectionSnapshot snapshot = new SpecCollectionReader()
            .Load(fixture.Root, "docs/Shop.manifest.md");

        Assert.Equal(1, snapshot.SchemaVersion);
        Assert.Equal("Shop", snapshot.Manifest.System);
        Assert.Equal("docs/Shop.spec.md", snapshot.Manifest.BaseSpec);
        Assert.Equal(2, snapshot.Manifest.DeclaredSpecCount);
        Assert.Equal(
            ["docs/Shop.spec.md", "docs/Shop.Domain.spec.md"],
            snapshot.Manifest.Inventory.Select(item => item.Path));
        Assert.Equal("Draft", snapshot.Manifest.Inventory[1].State);
        Assert.Equal(1, snapshot.Manifest.Inventory[1].Tier);
        Assert.Equal(["docs/Shop.spec.md"], snapshot.Manifest.Inventory[1].Dependencies);
        Assert.Equal(["docs/Shop.Domain.spec.md"], snapshot.Manifest.ExecutionOrder.Single().Documents);

        SpecCollectionDeclaration component = Assert.Single(
            Assert.Single(snapshot.Documents[0].Declarations).Members);
        Assert.Equal("authoredComponent", component.Kind);
        Assert.Equal("Shop.Domain", component.Name);
        Assert.Equal("src/Shop.Domain", component.Details["path"].GetString());
        Assert.Equal("docs/Shop.spec.md", component.Source.Path);
        Assert.Equal(7, component.Source.Line);
        Assert.Equal(5, component.Source.Column);
        SpecCollectionDeclaration module = Assert.Single(snapshot.Documents[1].Declarations);
        Assert.Equal("Shop.Domain", module.Name);
        SpecCollectionDeclaration moduleComponent = Assert.Single(module.Members);
        Assert.Equal("Shop.Domain", moduleComponent.Name);
        SpecCollectionDeclaration contract = Assert.Single(moduleComponent.Members);
        Assert.Equal("contract", contract.Kind);
        Assert.Equal("guarantees", Assert.Single(contract.Members).Name);
        Assert.Empty(snapshot.References);
    }

    [Fact]
    public void Load_ResolvesReferencesBetweenBlocksInTheSameDocument()
    {
        using CollectionFixture fixture = new();
        fixture.WriteManifest("Shop.spec.md | Base | Draft | -- | None");
        fixture.WriteDocument("Shop.spec.md", """
            ```spec
            system Shop {
                target: "net10.0";
                responsibility: "Example system.";
                authored component Shop.Host {
                    kind: application;
                    path: "src/Shop.Host";
                    responsibility: "Hosts the application.";
                }
                authored component Shop.Domain {
                    kind: library;
                    path: "src/Shop.Domain";
                    responsibility: "Owns domain logic.";
                }
            }
            ```

            ```spec
            topology ShopTopology {
                allow Shop.Host -> Shop.Domain;
            }
            ```
            """);

        SpecCollectionDocument document = Assert.Single(new SpecCollectionReader()
            .Load(fixture.Root, "docs/Shop.manifest.md").Documents);

        Assert.Equal(SpecCollectionParseStatus.Complete, document.ParseStatus);
        Assert.Empty(document.Diagnostics);
    }

    [Fact]
    public void Load_MissingDocumentRetainsInventoryEntryAndOtherDocuments()
    {
        using CollectionFixture fixture = new();
        fixture.WriteManifest(
            "Shop.spec.md | Base | Draft | -- | None",
            "Shop.Domain.spec.md | Module | Draft | 1 | Shop.spec.md");
        fixture.WriteDocument("Shop.spec.md", ValidSystemDocument);

        SpecCollectionSnapshot snapshot = new SpecCollectionReader()
            .Load(fixture.Root, "docs/Shop.manifest.md");

        Assert.Equal(2, snapshot.Documents.Count);
        Assert.Equal(SpecCollectionAvailability.Available, snapshot.Documents[0].Availability);
        Assert.Equal(SpecCollectionAvailability.Missing, snapshot.Documents[1].Availability);
        Assert.Equal(SpecCollectionParseStatus.NotAttempted, snapshot.Documents[1].ParseStatus);
        Assert.Contains(snapshot.Documents[1].Diagnostics, diagnostic =>
            diagnostic.Severity == "error" && diagnostic.Message.Contains("was not found", StringComparison.Ordinal));
        Assert.Single(snapshot.Documents[0].Declarations);
    }

    [Fact]
    public void Load_PartialParseRetainsValidDeclarationsAndDocumentDiagnostics()
    {
        using CollectionFixture fixture = new();
        fixture.WriteManifest("Shop.spec.md | Base | Draft | -- | None");
        fixture.WriteDocument("Shop.spec.md", """
            ```spec
            system Shop {
                target: "net10.0";
                responsibility: "Example system.";
            }
            ```

            ```spec
            system {
            ```
            """);

        SpecCollectionDocument document = new SpecCollectionReader()
            .Load(fixture.Root, "docs/Shop.manifest.md")
            .Documents.Single();

        Assert.Equal(SpecCollectionParseStatus.Partial, document.ParseStatus);
        Assert.Contains(document.Declarations, declaration => declaration.Name == "Shop");
        Assert.NotEmpty(document.Diagnostics);
    }

    [Fact]
    public void Load_ReportsMarkdownLinksAsUnverifiedReferences()
    {
        using CollectionFixture fixture = new();
        fixture.WriteManifest(
            "Shop.spec.md | Base | Draft | -- | None",
            "Shop.Domain.spec.md | Module | Draft | 1 | Shop.spec.md");
        fixture.WriteDocument("Shop.spec.md", ValidSystemDocument);
        fixture.WriteDocument("Shop.Domain.spec.md", """
            # Shop Domain

            See [the system](Shop.spec.md#system-declaration).

            ```markdown
            [ignored](Shop.spec.md#not-a-real-reference)
            ```

            ```spec
            authored component Shop.Domain {
                kind: library;
                path: "src/Shop.Domain";
                status: existing;
                responsibility: "Owns the example domain model.";
            }
            ```
            """);

        SpecCollectionReference reference = Assert.Single(new SpecCollectionReader()
            .Load(fixture.Root, "docs/Shop.manifest.md")
            .References);

        Assert.Equal("markdownLink", reference.Kind);
        Assert.Equal("docs/Shop.Domain.spec.md", reference.Source.Path);
        Assert.Equal(3, reference.Source.Line);
        Assert.Equal(5, reference.Source.Column);
        Assert.Equal("docs/Shop.spec.md", reference.TargetPath);
        Assert.Equal("system-declaration", reference.TargetFragment);
        Assert.Equal(SpecCollectionTargetStatus.InCollection, reference.TargetStatus);
        Assert.Equal("unverified", reference.Verification);
    }

    [Fact]
    public void Load_RejectsInventoryPathsOutsideRepositoryRoot()
    {
        using CollectionFixture fixture = new();
        string outsideFilename = $"{Path.GetFileName(fixture.Root)}.outside.spec.md";
        string outsidePath = Path.Combine(Path.GetDirectoryName(fixture.Root)!, outsideFilename);
        fixture.WriteDocument("Shop.spec.md", ValidSystemDocument);
        File.WriteAllText(outsidePath, """
            ```spec
            system Leaked {
                target: "net10.0";
                responsibility: "Outside the repository.";
            }
            ```
            """);
        fixture.WriteManifest(
            "Shop.spec.md | Base | Draft | -- | None",
            $"../../{outsideFilename} | Module | Draft | 1 | None");

        try
        {
            SpecCollectionSnapshot snapshot = new SpecCollectionReader()
                .Load(fixture.Root, "docs/Shop.manifest.md");

            Assert.Null(snapshot.Manifest.Inventory[1].Path);
            Assert.Equal(SpecCollectionAvailability.InvalidPath, snapshot.Documents[1].Availability);
            Assert.Equal(SpecCollectionParseStatus.NotAttempted, snapshot.Documents[1].ParseStatus);
            Assert.Empty(snapshot.Documents[1].Declarations);
        }
        finally
        {
            File.Delete(outsidePath);
        }
    }

    [Fact]
    public void Serialize_IsDeterministicAndUsesRepositoryRelativePaths()
    {
        using CollectionFixture fixture = new();
        fixture.WriteManifest("Shop.spec.md | Base | Draft | -- | None");
        fixture.WriteDocument("Shop.spec.md", ValidSystemDocument);
        SpecCollectionReader reader = new();
        SpecCollectionSnapshot first = reader.Load(fixture.Root, "docs/Shop.manifest.md");
        SpecCollectionSnapshot second = reader.Load(fixture.Root, "docs/Shop.manifest.md");

        string firstJson = SpecCollectionJson.Serialize(first);
        string secondJson = SpecCollectionJson.Serialize(second);
        using JsonDocument json = JsonDocument.Parse(firstJson);

        Assert.Equal(firstJson, secondJson);
        Assert.Equal(1, json.RootElement.GetProperty("schemaVersion").GetInt32());
        Assert.Equal("docs/Shop.spec.md", json.RootElement
            .GetProperty("documents")[0].GetProperty("path").GetString());
        Assert.DoesNotContain(fixture.Root.Replace('\\', '/'), firstJson, StringComparison.OrdinalIgnoreCase);
        Assert.Contains("\"availability\": \"available\"", firstJson, StringComparison.Ordinal);
    }

    private const string ValidSystemDocument = """
        ```spec
        system Shop {
            target: "net10.0";
            responsibility: "Example system.";
        }
        ```
        """;

    private sealed class CollectionFixture : IDisposable
    {
        public CollectionFixture()
        {
            Root = Path.Combine(Path.GetTempPath(), $"spec-collection-{Guid.NewGuid():N}");
            Directory.CreateDirectory(Path.Combine(Root, "docs"));
        }

        public string Root { get; }

        public void WriteManifest(params string[] inventoryRows)
        {
            string[] executionRows = inventoryRows
                .Where(row => row.Split('|')[3].Trim() == "1")
                .Select((row, index) => $"{index + 1}. {row.Split('|')[0].Trim()}")
                .ToArray();
            string[] lines =
            [
                "# Shop Manifest",
                "",
                "## System",
                "| Field | Value |",
                "|---|---|",
                "| System | Shop |",
                "| Base spec | Shop.spec.md |",
                "| Target | net10.0 |",
                $"| Spec count | {inventoryRows.Length} |",
                "",
                "## Lifecycle States",
                "| State | Meaning | Tracked by |",
                "|---|---|---|",
                "| Draft | Written but not reviewed. | Created date |",
                "",
                "## Spec Inventory",
                "| Filename | Type | State | Tier | Dependencies |",
                "|---|---|---|---|---|",
                .. inventoryRows.Select(row => $"| {row} |"),
                "",
                "## Execution Order",
                "### Tier 1: Depends on the base spec",
                .. executionRows,
                "",
            ];
            File.WriteAllText(
                Path.Combine(Root, "docs", "Shop.manifest.md"),
                string.Join('\n', lines));
        }

        public void WriteDocument(string relativePath, string content)
        {
            string fullPath = Path.Combine(Root, "docs", relativePath);
            Directory.CreateDirectory(Path.GetDirectoryName(fullPath)!);
            File.WriteAllText(fullPath, content);
        }

        public void Dispose()
        {
            foreach (string file in Directory.EnumerateFiles(Root, "*", SearchOption.AllDirectories))
                File.Delete(file);
            foreach (string directory in Directory.EnumerateDirectories(Root, "*", SearchOption.AllDirectories)
                .OrderByDescending(path => path.Length))
                Directory.Delete(directory);
            Directory.Delete(Root);
        }
    }
}
