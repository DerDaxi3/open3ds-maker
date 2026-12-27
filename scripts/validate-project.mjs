import Ajv from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const __dirname = dirname(fileURLToPath(import.meta.url));
const schemaPath = join(__dirname, "../project-format/schema.json");
const schema = JSON.parse(readFileSync(schemaPath, "utf8"));

const ajv = new Ajv({ allErrors: true, strict: false });
const validate = ajv.compile(schema);

const file = process.argv[2];
if (!file) {
  console.error("Usage: node scripts/validate-project.mjs <project.o3dsproj>");
  process.exit(2);
}

let data;
try {
  data = JSON.parse(readFileSync(file, "utf8"));
} catch (err) {
  console.error(`✗ ${file}: cannot read/parse JSON — ${err.message}`);
  process.exit(2);
}

if (validate(data)) {
  console.log(`✓ ${file} is valid (format_version ${data.format_version})`);
} else {
  console.error(`✗ ${file} is invalid:`);
  for (const err of validate.errors ?? []) {
    const path = err.instancePath || "/";
    console.error(`  - ${path} ${err.message}`);
  }
  process.exit(1);
}
