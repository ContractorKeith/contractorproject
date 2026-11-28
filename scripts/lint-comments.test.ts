import { describe, expect, it } from "vitest";

import { commentsIn } from "./lint-comments.mjs";

const texts = (file: string, source: string) => commentsIn(file, source).map((c: { text: string }) => c.text);

describe("comment lint", () => {
  it("finds Rust line, doc, and nested block comments but not strings, raw strings, or lifetimes", () => {
    const source = [
      "/// doc",
      "fn f<'a>(s: &'a str) -> &'a str { s } // trailing",
      "let url = \"http://x\"; let raw = r#\"// not\"#; let c = '/';",
      "/* outer /* inner */ still */",
    ].join("\n");
    expect(texts("a.rs", source)).toEqual(["/// doc", "// trailing", "/* outer /* inner */ still */"]);
  });

  it("finds TypeScript and JSX comments but skips strings, regexes, and directives", () => {
    const source = [
      "// @ts-expect-error narrowed in test",
      "const re = /\\/\\//; const s = \"// no\";",
      "const el = <div>{/* jsx */}</div>; // tail",
    ].join("\n");
    expect(texts("a.tsx", source).sort()).toEqual(["/* jsx */", "// tail"].sort());
  });

  it("finds YAML comments but keeps pinned action version tags and quoted hashes", () => {
    const source = ["# header", "uses: actions/checkout@abc # v6", "run: echo '#not'"].join("\n");
    expect(texts("a.yml", source)).toEqual(["# header"]);
  });
});
