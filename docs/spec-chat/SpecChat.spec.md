# SpecChat -- System Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | None (base system specification) |

This specification describes the SpecChat language SDK and MCP server as they exist
in `src/MCPServer/DotNet`. It records the current structure so that feature specs,
such as the realization workflow, have a base to extend. Component paths are relative
to the repository root.

The language SDK owns SpecLang semantics. The MCP server exposes the SDK to agents
as read-only parsing, validation, manifest and realization tools.

## Context

```spec
person SpecAuthor {
    description: "Human who writes SpecLang commitments in .spec.md
                  and .manifest.md files.";
}

person AgentHost {
    description: "LLM agent that reads specifications through MCP tools
                  and realizes them as code.";
}

SpecAuthor -> SpecChat : "Authors and reviews specification collections.";
AgentHost -> SpecChat : "Parses, validates and extracts specification content over MCP stdio.";
```

## System Declaration

```spec
system SpecChat {
    target: "net10.0";
    responsibility: "Parse, validate and query SpecLang specifications
                     embedded in Markdown, and expose those capabilities
                     to agents through a Model Context Protocol server.";

    authored component SpecChat.Language {
        kind: library;
        path: "src/MCPServer/DotNet/SpecChat.Language";
        status: existing;
        responsibility: "SpecLang SDK. Extracts spec blocks from Markdown,
                         lexes, parses into an AST, runs semantic analysis,
                         parses manifests and reports diagnostics with
                         source locations. Includes The Standard extension.";
    }

    authored component SpecChat.Mcp {
        kind: application;
        path: "src/MCPServer/DotNet/SpecChat.Mcp";
        status: existing;
        responsibility: "MCP stdio server packaged as the specchat-mcp tool.
                         Exposes parsing, validation, manifest and
                         realization tools that return JSON.";
    }

    authored component SpecChat.Language.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Language.Tests";
        status: existing;
        responsibility: "Unit tests for the lexer, parser, semantic analyzer,
                         spec block extractor, manifest parser and The
                         Standard extension.";
    }

    authored component SpecChat.Mcp.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Mcp.Tests";
        status: existing;
        responsibility: "Unit tests for the MCP parsing, validation,
                         manifest and realization tools.";
    }

    consumed component ModelContextProtocol {
        source: nuget("ModelContextProtocol");
        version: "1.2.0";
        responsibility: "MCP server runtime, stdio transport and attribute-based tool registration.";
        used_by: [SpecChat.Mcp];
    }

    consumed component Microsoft.Extensions.Hosting {
        source: nuget("Microsoft.Extensions.Hosting");
        version: "8.0.1";
        responsibility: "Generic host, dependency injection and logging for the MCP server.";
        used_by: [SpecChat.Mcp];
    }

    consumed component xunit {
        source: nuget("xunit");
        version: "2.9.3";
        responsibility: "Unit testing framework.";
        used_by: [SpecChat.Language.Tests, SpecChat.Mcp.Tests];
    }
}
```

## Topology

```spec
topology Dependencies {
    allow SpecChat.Mcp -> SpecChat.Language;
    allow SpecChat.Language.Tests -> SpecChat.Language;
    allow SpecChat.Mcp.Tests -> SpecChat.Mcp;
    allow SpecChat.Mcp.Tests -> SpecChat.Language;

    deny SpecChat.Language -> SpecChat.Mcp;
    deny SpecChat.Language -> SpecChat.Language.Tests;
    deny SpecChat.Language -> SpecChat.Mcp.Tests;
    deny SpecChat.Mcp -> SpecChat.Mcp.Tests;

    rationale {
        context "Agents and other consumers depend on one implementation
                 of SpecLang semantics.";
        decision "SpecChat.Language has no project dependencies.
                  SpecChat.Mcp is a thin tool layer over the SDK.";
        consequence "The SDK can be consumed by the MCP server, tests and
                     experimental tools without a competing parser.";
    }
}
```

## Constraints

```spec
constraint LanguageOwnsSemantics {
    scope: [SpecChat.Mcp];
    rule: "Parse and analyze SpecLang only through SpecChat.Language.
           Tools consume its AST and diagnostics and do not
           implement a competing SpecLang parser.";

    rationale "AGENTS.md requires language semantics to live in
               SpecChat.Language so every consumer sees the same
               meaning and diagnostics.";
}

constraint ReadOnlyTools {
    scope: [SpecChat.Mcp];
    rule: "Tools read specification files and return JSON results.
           They do not write files, start processes or advance
           lifecycle state. Lifecycle changes are returned as
           proposed edits.";

    rationale "Specification files remain under the author's control.
               Agents apply proposed changes through their own reviewed
               edits.";
}
```

## Contracts

```spec
contract McpToolBoundary {
    requires filePath != "";
    guarantees "Each tool returns a JSON document.";
    guarantees "Missing files and failures are reported as JSON errors,
                not unhandled exceptions.";
    guarantees "Parse and semantic diagnostics are included with their
                source locations.";
}
```

## Phases

```spec
phase Language {
    produces: [SpecChat.Language, SpecChat.Language.Tests];

    gate Compile {
        command: "dotnet build src/MCPServer/DotNet/SpecChat.Language";
        expects: "zero errors";
    }

    gate Test {
        command: "dotnet test src/MCPServer/DotNet/SpecChat.Language.Tests";
        expects: "all tests pass";
    }
}

phase Server {
    requires: Language;
    produces: [SpecChat.Mcp, SpecChat.Mcp.Tests];

    gate Compile {
        command: "dotnet build src/MCPServer/DotNet/SpecChat.Mcp";
        expects: "zero errors";
    }

    gate Test {
        command: "dotnet test src/MCPServer/DotNet/SpecChat.Mcp.Tests";
        expects: "all tests pass";
    }
}
```

The test gates are release and merge gates. During implementation, `AGENTS.md`
requires focused runs of named test methods instead.

## Platform Realization

```spec
dotnet solution SpecChat {
    format: slnx;
    startup: SpecChat.Mcp;

    rationale "The existing solution file is
               src/MCPServer/DotNet/SpecChat.slnx. It lists the four
               projects without solution folders.";
}
```

## Open Items

- Package policy is not yet declared. The current dependencies are listed as
  consumed components.
- The test projects also reference `Microsoft.NET.Test.Sdk`, `xunit.runner.visualstudio`
  and `coverlet.collector`. They are omitted as test tooling.
