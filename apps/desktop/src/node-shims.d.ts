// The UI test environment is Node, but the app build does not ship Node types.
// These narrow declarations cover exactly what the screenshot fixture uses, so
// no extra @types package is needed.

declare const process: {
  env: Record<string, string | undefined>;
};

declare module "node:fs" {
  export function mkdirSync(path: string, options?: { recursive?: boolean }): void;
  export function readFileSync(path: string, encoding: "utf8"): string;
  export function writeFileSync(path: string, data: string): void;
}

declare module "node:path" {
  export function join(...parts: string[]): string;
}
