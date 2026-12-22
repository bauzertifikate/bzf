# Versioning and compatibility

BZF has three independent version identifiers:

| Identifier | Meaning | Current value |
|---|---|---|
| Specification edition / Git release tag | A complete, reproducible snapshot of schemas, documentation and tests | `0.6.0` / `v0.6.0` |
| Document `schema` | The version of that document's data contract | `1.0` to `1.4`, per document (below) |
| Store `format` | The project folder and revision format | `bzf/1` |

The separate EPBD proposal uses `bzf-epbd/0.1`. Its version is independent of the main BZF specification.

## Document versions

A document says in `schema` which version of its contract it uses. A writer writes the lowest version that has what
the document uses, and a document is raised only when it is changed. A minor version adds and takes nothing away.
The one exception is a building's `1.4`, which changes what an absent `phase` means and says what a `count` does to the
ratings.

| Document | Version | Edition | What it brought |
|---|---|---|---|
| Building | `1.2` | 0.4 | Components, roof openings and dormers, walls between parts, facts for a balance by zones, evidence, classifications |
| | `1.3` | 0.5 | `roofSlopes` |
| | `1.4` | 0.6 | An absent `phase` is not stated (before: `new`); `count` multiplies every rating; `surfaces`, `areas`, `heatedVolume`, `dimensions`, `roofConstruction` and a slope's `construction`, `holes`, `openBelow`, `outline`, an airtightness category, a dataset's `note`, `calorificBasis`, `seasonalPerformanceFactor` |
| Roadmap | `1.1` | 0.4 | `app` changes and the other additions of 0.4 |
| | `1.2` | 0.6 | A change's `was`; `calorificBasis` of prices and targets |
| Variant | `1.0` | 0.4 | |
| | `1.1` | 0.6 | A change's `was` |
| Result record | `1.1` | 0.4 | `status`, `tags`, `delivered`, `generation`, `files` and the other additions of 0.4 |
| | `1.2` | 0.6 | `building` |
| Plan state, plan import, costs, consumption | `1.1` | 0.4 | The additions of 0.4 |
| `received.json` | `1.1` | 0.6 | `schema` itself (absent: `1.0`) and a file's `class` |
| `versand.json` | `1.1` | 0.6 | `schema` itself (absent: `1.0`) and `building` |
| `project.json` | `1.1` | 0.6 | `needsEdition` |

Every other document is `1.0`. A table of values per item and a party are `1.0` too.

## Stable contracts

Within a stable document major version:

- Existing valid documents remain valid.
- Existing fields retain their meaning, units and interpretation.
- Additions are optional. A new required field, a narrower accepted range, a field removal or rename, or a changed
  unit is a breaking change and requires a new major version.
- New values must follow the existing open-value convention. Readers preserve values they do not understand.
- Changes to defaults that alter existing documents' interpretation are breaking changes too.

Edition 0.6 broke the last rule once, before 1.0 and on purpose: the meaning of an absent `phase` in the stable
`common.json`. Documents written before keep their meaning, because it goes by the building's `schema` version
([CHANGELOG.md](CHANGELOG.md), 0.6.0).

Schema validity alone does not prove compatibility. Changes must also be reviewed for meaning, defaults, round-trip
preservation and their effect on existing readers. Add regression fixtures for changed behavior.

`./check.sh` guards the names the last released edition typed (`tools/check/tests/released.rs`, against that
edition's schemas, kept unchanged in `tools/check/tests/edition-<edition>/`; a patch edition, whose schemas are those
of its x.y.0, adds no copy, so the guard stays on x.y.0): no name under `properties` or `$defs`
and no `enum` value of the release may disappear, and no `required` list of the release may gain a name. A deliberate
removal, possible in a draft before 1.0, is recorded with its reason in that test's `REMOVED` list and described in the
changelog.

Readers and writers preserve unknown fields and values. They do not migrate documents merely by opening them.
Newer major versions are opened read-only where supported by the project's compatibility rules. Preserving an unknown
feature does not mean understanding it: a calculator or other processor must report unsupported features that affect
its output, rather than silently ignoring them. Unresolved conflicts likewise need an explicit handling policy.

## Drafts before specification 1.0

The initial public release includes schemas marked `x-bzf-status: draft`. These are not yet stable contracts and may
change incompatibly before specification 1.0. Every such change must be described in the changelog with migration
guidance, and requires a new specification minor edition. Stable schemas keep their compatibility promise even
while the overall specification is 0.x.

Specification 1.0 is planned to make the building document and the project as one `.bzf` file stable. Other schemas
(results, tables of values per item, plan imports, the store's merge, signatures, the EPBD proposal) may stay drafts
beyond it, and so may single members of a stable schema whose description begins "Draft until spec 1.0." or says that
it is a draft: a member marked so may still change in a minor edition, and the changelog says how.

Once specification 1.0 is released, compatible additions use minor specification releases and editorial corrections
use patch releases. Breaking format changes require a major specification release and the relevant document/store
major-version changes. During 0.x, patch releases must not break either draft or stable contracts.

A patch edition never changes a schema: the schemas of x.y.z are those of x.y.0, byte for byte, and a patch
corrects only text, examples, tests or programs. So a reader that reads x.y.0 reads every x.y.z, and may accept any
edition x.y.z where it accepts x.y.0.

## Reproducible releases

Release tags are immutable: do not move, replace or reuse them. Corrections get a new release.
Consumers should pin a release tag or, for exact dependency pinning, its commit SHA. `main` is development work.

The canonical `$id` URLs identify schema families. The repository retains the existing IDs under
`https://bauzertifikate.de/schema/`; deployment of those URLs is separate from this repository's release.
For a reproducible validator, load the schema files from a pinned release and register them locally by `$id`.
Do not depend on a mutable website response to reproduce an old validation result.

Before releasing, run `./check.sh`, update `CHANGELOG.md`, and state any draft changes, affected document versions,
migration steps and newly supported features. Keep old tags and their schema files available.
