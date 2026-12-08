import { readFile, access } from "node:fs/promises";

const required = [
  "docs/operating-model.md",
  "templates/agent-task.md",
  "templates/repository-onboarding.md"
];
for (const file of required) {
  await access(new URL(`../${file}`, import.meta.url));
}
const task = await readFile(new URL("../templates/agent-task.md", import.meta.url), "utf8");
for (const heading of ["Objective", "Non-goals", "Allowed operations", "Prohibited operations", "Acceptance criteria", "Validation", "Rollback"]) {
  if (!task.includes(heading)) throw new Error(`Agent task template missing section: ${heading}`);
}
const pkg = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8"));
if (!pkg.scripts?.validate) throw new Error("package.json must define npm run validate");
console.log("Automation templates and package manifest validated.");
