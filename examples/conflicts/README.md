# A building as a merge left it

[`buero-am-kanal-index-b.json`](buero-am-kanal-index-b.json) is the building of
[Büro am Kanal](../buero-am-kanal/) as the merge of the model's Index b left it (README, "Imports of a source model"):
the south window's U-value had been corrected by a person to 0.9 W/(m²·K), the manufacturer's declaration, while the
model changed it from 1.3 to 1.1. A model read from IFC makes such a field a conflict that names the model's value and
puts it first:

```json
"uValue": { "$conflict": { "base": 1.3, "values": [1.1, 0.9], "model": 1.1 } }
```

Until a person settles it, every reader calculates with the model's value; a method may also refuse to calculate
before it is settled. The project's building is the same document after a person settled it by the declaration
(`"uValue": 0.9`); the import's `outcome` still records what the merge did (`state` `conflict`, `event` `changed`).
`tools/check/tests/documents.rs` checks that the two differ in that one value only.
