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
if (typeof ts.createProgram !== "function") {
  emit({ unsupported: String(ts.version) });
  process.exit(0);
}

const OVERRIDES = path.resolve("/__tspure__/purets-overrides.d.ts");
const OVERRIDES_TEXT = `interface JSON {
  parse(text: string, reviver?: (this: any, key: string, value: any) => any): unknown;
}
`;

function projectResolution() {
  const configPath = ts.findConfigFile(process.cwd(), ts.sys.fileExists, "tsconfig.json");
  if (!configPath) return {};
  const read = ts.readConfigFile(configPath, ts.sys.readFile);
  if (read.error) return {};
  const { options } = ts.parseJsonConfigFileContent(read.config, ts.sys, path.dirname(configPath));
  const resolution = { baseUrl: options.baseUrl, paths: options.paths, pathsBasePath: options.pathsBasePath };
  return Object.fromEntries(Object.entries(resolution).filter(([, value]) => value !== undefined));
}

const options = {
  ...projectResolution(),
  strict: true,
  noEmit: true,
  target: ts.ScriptTarget.ES2023,
  module: ts.ModuleKind.NodeNext,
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

const PURE_LIBRARY_MEMBERS = new Map(
  Object.entries({
    Math: "abs acos acosh asin asinh atan atanh atan2 ceil cbrt cos cosh exp expm1 floor fround hypot imul log log1p log2 log10 max min pow round sign sin sinh sqrt tan tanh trunc clz32",
    ObjectConstructor: "is keys values entries fromEntries hasOwn",
    ArrayConstructor: "isArray of",
    Array: "at concat every filter find findIndex findLast findLastIndex flat flatMap includes indexOf join lastIndexOf map reduce reduceRight slice some toReversed toSorted toSpliced with",
    ReadonlyArray: "at concat every filter find findIndex findLast findLastIndex flat flatMap includes indexOf join lastIndexOf map reduce reduceRight slice some toReversed toSorted toSpliced with",
    String: "at charAt charCodeAt codePointAt concat endsWith includes indexOf lastIndexOf normalize padEnd padStart repeat replace replaceAll slice split startsWith substring toLowerCase toUpperCase trim trimEnd trimStart toString valueOf",
    StringConstructor: "fromCharCode fromCodePoint",
    Number: "toExponential toFixed toPrecision toString valueOf",
    NumberConstructor: "isFinite isInteger isNaN isSafeInteger parseFloat parseInt",
    Boolean: "toString valueOf",
    JSON: "parse stringify",
  }).map(([owner, names]) => [owner, new Set(names.split(" "))]),
);
const PURE_LIBRARY_GLOBALS = new Set([
  "parseInt", "parseFloat", "isFinite", "isNaN",
  "encodeURI", "encodeURIComponent", "decodeURI", "decodeURIComponent",
]);

const checker = program.getTypeChecker();

const isRuntimeFunction = (node) =>
  ts.isArrowFunction(node) || ts.isFunctionExpression(node) ||
  ts.isFunctionDeclaration(node) || ts.isMethodDeclaration(node) ||
  ts.isGetAccessorDeclaration(node) || ts.isSetAccessorDeclaration(node);

const isDefaultLibrary = (file) => program.isSourceFileDefaultLibrary(file);

function purityErrorsOf(sourceFile) {
  const errors = [];
  const seen = new Set();
  function report(node, message) {
    const line = sourceFile.getLineAndCharacterOfPosition(node.getStart()).line + 1;
    const key = `${line}:${message}`;
    if (!seen.has(key)) {
      seen.add(key);
      errors.push({ line, code: "PURETS", message });
    }
  }
  function isStatelessRegexLiteral(node) {
    if (!node || node.kind !== ts.SyntaxKind.RegularExpressionLiteral) return false;
    const flags = node.text.slice(node.text.lastIndexOf("/") + 1);
    return !flags.includes("g") && !flags.includes("y");
  }
  function hasStatelessRegexReceiver(node) {
    if (ts.isIdentifier(node) && node.parent && ts.isPropertyAccessExpression(node.parent) && node.parent.name === node) {
      node = node.parent;
    }
    if (!ts.isPropertyAccessExpression(node) && !ts.isElementAccessExpression(node)) return false;
    let receiver = node.expression;
    while (ts.isParenthesizedExpression(receiver)) receiver = receiver.expression;
    if (isStatelessRegexLiteral(receiver)) return true;
    if (!ts.isIdentifier(receiver)) return false;
    const declaration = checker.getSymbolAtLocation(receiver)?.valueDeclaration;
    return Boolean(
      declaration && ts.isVariableDeclaration(declaration) &&
      declaration.getSourceFile() === sourceFile &&
      ts.isVariableDeclarationList(declaration.parent) &&
      (declaration.parent.flags & ts.NodeFlags.Const) &&
      isStatelessRegexLiteral(declaration.initializer),
    );
  }
  function checkCallableType(node, type) {
    if (type.isUnionOrIntersection()) {
      for (const part of type.types) checkCallableType(node, part);
      return;
    }
    const symbol = type.getSymbol();
    if (symbol?.name === "Function" && symbol.declarations?.some((it) => isDefaultLibrary(it.getSourceFile()))) {
      report(node, "Dynamic Function values are not allowed. Use a checked function with a concrete signature.");
    }
    for (const signature of type.getCallSignatures()) {
      const declaration = signature.getDeclaration();
      if (!declaration) {
        report(node, "Callable provenance is unknown; this operation is not allowed in pure code.");
        continue;
      }
      const file = declaration.getSourceFile();
      if (!isDefaultLibrary(file) && !isOverrides(file.fileName)) continue;
      const owner = declaration.parent?.name?.text;
      const name = declaration.name?.text;
      const allowed = PURE_LIBRARY_MEMBERS.get(owner)?.has(name) ||
        (ts.isFunctionDeclaration(declaration) && PURE_LIBRARY_GLOBALS.has(name)) ||
        (owner === "RegExp" && name === "test" && hasStatelessRegexReceiver(node));
      if (!allowed) {
        report(node, `Standard-library operation '${owner ? owner + "." : ""}${name || "call"}' is not allowed. Only reviewed pure operations may be used.`);
      }
    }
  }
  function absurdThrow(fn) {
    const [param] = fn.parameters;
    const takesNever = fn.parameters.length === 1 && !param.dotDotDotToken && !param.initializer &&
      ts.isIdentifier(param.name) && param.type?.kind === ts.SyntaxKind.NeverKeyword;
    const body = fn.body;
    if (!takesNever || !body || !ts.isBlock(body) || body.statements.length !== 1) return undefined;
    const [statement] = body.statements;
    return ts.isThrowStatement(statement) ? statement.expression : undefined;
  }
  const permittedErrors = new Set();
  function walk(node) {
    if (isRuntimeFunction(node)) {
      const thrown = absurdThrow(node);
      if (thrown && ts.isNewExpression(thrown) && ts.isIdentifier(thrown.expression) && thrown.expression.text === "Error") {
        permittedErrors.add(thrown.expression);
      }
    }
    const isMemberReceiver = node.parent &&
      (ts.isPropertyAccessExpression(node.parent) || ts.isElementAccessExpression(node.parent)) &&
      node.parent.expression === node;
    const isBindingSource = node.parent && ts.isVariableDeclaration(node.parent) &&
      node.parent.initializer === node && ts.isObjectBindingPattern(node.parent.name);
    if (!isMemberReceiver && !isBindingSource &&
        (ts.isIdentifier(node) || ts.isPropertyAccessExpression(node) || ts.isElementAccessExpression(node))) {
      if (!permittedErrors.has(node)) checkCallableType(node, checker.getTypeAtLocation(node));
    }
    if (ts.isCallExpression(node) || ts.isTaggedTemplateExpression(node)) {
      const callee = ts.isCallExpression(node) ? node.expression : node.tag;
      const type = checker.getTypeAtLocation(callee);
      if (type.flags & ts.TypeFlags.Any) {
        report(node, "Calling a value of type 'any' is not allowed. Callable purity cannot be checked.");
      }
      checkCallableType(callee, type);
    }
    if (isRuntimeFunction(node) && node.body && !ts.isSetAccessorDeclaration(node)) {
      const signature = checker.getSignatureFromDeclaration(node);
      if (signature) {
        const type = checker.getReturnTypeOfSignature(signature);
        const name = checker.typeToString(type);
        const absurdNever = Boolean(type.flags & ts.TypeFlags.Never) && absurdThrow(node) !== undefined;
        if (type.flags & (ts.TypeFlags.Any | ts.TypeFlags.Unknown | ts.TypeFlags.Void | ts.TypeFlags.Never) && !absurdNever) {
          report(node, `Function infers return type '${name}'. Functions must return a concrete data type.`);
        }
        if (checker.getPromisedTypeOfPromise(type)) {
          report(node, `Function infers return type '${name}'. Async/Promise types are not allowed.`);
        }
      }
    }
    ts.forEachChild(node, walk);
  }
  walk(sourceFile);
  return errors.sort((a, b) => a.line - b.line);
}

input.files.forEach((file, index) => {
  const sourceFile = program.getSourceFile(file);
  const errors = sourceFile ? [...diagnosticsOf(sourceFile), ...purityErrorsOf(sourceFile)] : [];
  emit({ index, errors });
});
