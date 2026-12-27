import Ajv from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = join(__dirname, "..");
const schema = JSON.parse(
  readFileSync(join(root, "project-format/schema.json"), "utf8"),
);
const example = JSON.parse(
  readFileSync(join(root, "examples/minimal-project/project.o3dsproj"), "utf8"),
);

const ajv = new Ajv({ allErrors: true, strict: false });
const validate = ajv.compile(schema);

let passed = 0;
let failed = 0;

function check(name, condition) {
  if (condition) {
    passed++;
    console.log(`  ✓ ${name}`);
  } else {
    failed++;
    console.error(`  ✗ ${name}`);
  }
}

function expectValid(name, data) {
  const ok = validate(data);
  check(name, ok);
  if (!ok) {
    for (const err of validate.errors ?? []) {
      console.error(`      ${err.instancePath || "/"} ${err.message}`);
    }
  }
}

function expectInvalid(name, data) {
  const ok = validate(data);
  check(name, !ok);
}

const clone = () => JSON.parse(JSON.stringify(example));

console.log("Schema tests for .o3dsproj (format_version 1.0)\n");

expectValid("example project is valid", example);

{
  const d = clone();
  delete d.project;
  expectInvalid("missing required 'project' section is rejected", d);
}

{
  const d = clone();
  d.project.unique_id = "not-a-title-id";
  expectInvalid("invalid unique_id pattern is rejected", d);
}

{
  const d = clone();
  d.project.unique_id = "0004000000abcdef00"; // 18 chars, too long
  expectInvalid("18-char unique_id is rejected", d);
}

{
  const d = clone();
  d.screens.bottom.touch_enabled = "yes";
  expectInvalid("non-boolean touch_enabled is rejected", d);
}

{
  const d = clone();
  d.screens.bottom.touch_regions[0].rect = [10, 10, 80]; // only 3 values
  expectInvalid("touch rect with 3 values is rejected", d);
}

{
  const d = clone();
  d.scenes[0].objects[0].type = "nonexistent_type";
  expectInvalid("unknown object type is rejected", d);
}

{
  const d = clone();
  d.scenes = [];
  expectInvalid("empty scenes array is rejected", d);
}

{
  const d = clone();
  d.build.outputs = ["cia", "exe"];
  expectInvalid("unknown build output format is rejected", d);
}

{
  const d = clone();
  d.build.default_output = "3dsx";
  expectValid("default_output 3dsx is valid", d);
}

{
  const d = clone();
  d.unexpected_field = true;
  expectInvalid("unknown top-level field is rejected", d);
}

{
  const d = clone();
  d.input.move = "touchscreen";
  expectInvalid("invalid input mapping is rejected", d);
}

{
  const d = clone();
  d.rules = [
    {
      id: "rule_collect",
      event: "collect_item",
      target: "coin_1",
      actions: [{ action: "play_sound", params: { sound: "coin" } }],
    },
  ];
  expectValid("project with valid rules is valid", d);
}

{
  const d = clone();
  d.rules = [{ id: "r1", event: "not_an_event", actions: [] }];
  expectInvalid("unknown rule event is rejected", d);
}

{
  const d = clone();
  d.rules = [{ id: "r1", event: "level_start", actions: [{ action: "fly_to_moon" }] }];
  expectInvalid("unknown rule action is rejected", d);
}

{
  const d = clone();
  d.sources = [{ path: "src/my_code.c", language: "c" }];
  expectValid("project with valid sources is valid", d);
}

{
  const d = clone();
  d.sources = [{ path: "../evil.c" }];
  expectInvalid("source path with '..' is rejected by schema pattern", d);
}

console.log(`\n${passed} passed, ${failed} failed`);
process.exit(failed === 0 ? 0 : 1);
