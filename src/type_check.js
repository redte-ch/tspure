const fs = require("fs");
const path = require("path");

const input = JSON.parse(fs.readFileSync(0, "utf8"));
const emit = (value) => process.stdout.write(JSON.stringify(value) + "\n");

function loadTypeScript() {
  const paths = [process.cwd(), ...(process.env.NODE_PATH || "").split(path.delimiter).filter(Boolean)];
  try {
    return require(require.resolve("typescript", { paths }));
  } catch {
    return undefined;
  }
}

const ts = loadTypeScript();
if (!ts) {
  emit({ missing: "typescript" });
  process.exit(0);
}

const OVERRIDES = path.resolve("/__tspure__/purets-overrides.d.ts");
const OVERRIDES_TEXT = `interface JSON {
  parse(text: string, reviver?: (this: any, key: string, value: any) => any): unknown;
}
`;

const options = {
  strict: true,
  noEmit: true,
  target: ts.ScriptTarget.ES2023,
  moduleResolution: ts.ModuleResolutionKind.NodeNext,
  allowImportingTsExtensions: true,
  noUncheckedIndexedAccess: true,
  exactOptionalPropertyTypes: true,
  noImplicitReturns: true,
  noFallthroughCasesInSwitch: true,
  noPropertyAccessFromIndexSignature: true,
  ...input.options,
};

const host = ts.createCompilerHost(options);
const isOverrides = (fileName) => path.resolve(fileName) === OVERRIDES;
const baseGetSourceFile = host.getSourceFile;
host.getSourceFile = (fileName, languageVersion, onError, shouldCreate) =>
  isOverrides(fileName)
    ? ts.createSourceFile(fileName, OVERRIDES_TEXT, languageVersion, true)
    : baseGetSourceFile(fileName, languageVersion, onError, shouldCreate);
const baseFileExists = host.fileExists;
host.fileExists = (fileName) => isOverrides(fileName) || baseFileExists(fileName);
const baseReadFile = host.readFile;
host.readFile = (fileName) => (isOverrides(fileName) ? OVERRIDES_TEXT : baseReadFile(fileName));

const program = ts.createProgram([OVERRIDES, ...input.files], options, host);

function diagnosticsOf(sourceFile) {
  return [
    ...program.getSyntacticDiagnostics(sourceFile),
    ...program.getSemanticDiagnostics(sourceFile),
  ]
    .filter((diagnostic) => diagnostic.file && diagnostic.start !== undefined)
    .map((diagnostic) => ({
      line: diagnostic.file.getLineAndCharacterOfPosition(diagnostic.start).line + 1,
      code: `TS${diagnostic.code}`,
      message: ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"),
    }));
}

input.files.forEach((file, index) => {
  const sourceFile = program.getSourceFile(file);
  emit({ index, errors: sourceFile ? diagnosticsOf(sourceFile) : [] });
});
