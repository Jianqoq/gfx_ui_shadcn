import * as React from "react"
import { createRoot } from "react-dom/client"
import { TerminalIcon } from "lucide-react"
import { Button } from "./generated/components/button"
import {
  CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton,
  CodeBlockFooter, CodeBlockHeader, CodeBlockLine, CodeBlockTitle,
} from "./generated/components/code-block"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const kind = params.get("case") ?? "plain"
const rail = params.has("rail")
const plain = rail ? "one two three four five six seven eight nine ten ".repeat(30)
  : "$ cargo test --release --locked --workspace --all-features -- --nocapture\n\nrunning 14 tests\nFinished in 1.05s"
const numbered = "fn main() {\n    let title = \"Build\";\n\n    println!(\"{title}\");\n}"
const vertical = Array.from({ length: rail ? 80 : 14 }, (_, i) => "event " + String(i + 1).padStart(2, "0") + "  complete").join("\n")
const diff = [
  { variant: "highlighted" as const, text: "let threshold = 0.25;" },
  { variant: "removed" as const, text: "    stale_path_with_a_very_long_unbroken_identifier_in_the_middle()" },
  { variant: "added" as const, text: "    use_local_history();" },
  { variant: "default" as const, text: "" },
  { variant: "default" as const, text: "    Ok(())" },
]

function App() {
  const [wrap, setWrap] = React.useState(kind === "vertical")
  const section = ["sectioned", "diff", "rtl"].includes(kind)
  const source = kind === "plain" ? plain : kind === "vertical" ? vertical : kind === "empty" ? "" : numbered
  const copy = <CodeBlockCopyButton value={kind === "diff" ? diff.map(line => line.text).join("\n") : source} />
  return <main style={{ position: "absolute", left: 32, top: 36, width: kind === "diff" ? 332 : 430 }}>
    <CodeBlock data-testid="block" dir={kind === "rtl" ? "rtl" : "ltr"}
      size={kind === "diff" ? "sm" : "default"} variant={kind === "diff" ? "destructive" : "default"}>
      {section && <CodeBlockHeader>
        <CodeBlockTitle><TerminalIcon />{kind === "diff" ? "history.rs" : "build.rs"}</CodeBlockTitle>
        <CodeBlockActions>
          {kind === "diff" && <Button size="xs" variant="ghost" onClick={() => setWrap(!wrap)}>Wrap</Button>}
          {copy}
        </CodeBlockActions>
      </CodeBlockHeader>}
      {kind === "plain" && <CodeBlockActions>{copy}</CodeBlockActions>}
      <CodeBlockContent aria-label="Code output" wrap={wrap} lineNumbers={section}
        startLine={section ? 98 : 1} style={kind === "vertical" ? { height: 128 } : undefined}>
        {kind === "diff" ? diff.map((line, i) =>
          <CodeBlockLine variant={line.variant} key={i}>
            {i === 0 ? <><span style={{color: "#7f68d8"}}>let</span>{line.text.slice(3)}</> : line.text}
          </CodeBlockLine>
        ) : source}
      </CodeBlockContent>
      {section && <CodeBlockFooter>Rust · 5 lines</CodeBlockFooter>}
      {kind === "vertical" && <CodeBlockActions>{copy}</CodeBlockActions>}
    </CodeBlock>
  </main>
}
createRoot(document.getElementById("root")!).render(<App />)
