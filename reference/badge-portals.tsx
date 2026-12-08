import * as React from "react";
import { createPortal } from "react-dom";
import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");
const overlay = document.getElementById("portals")!;
const label = (text: string) => <Badge><span data-testid={text}>{text}</span></Badge>;

function Scene() {
  const [reversed, setReversed] = React.useState(false);
  const owner = (
    <div key="owner" data-testid="owner" style={{
      userSelect: params.get("policy") === "none" ? "none" : "all",
    }}>
      {label("Local")}
      {createPortal(
        <div>{label("Portal")}{createPortal(<div>{label("Nested")}</div>, overlay)}</div>,
        overlay,
      )}
    </div>
  );
  const tail = (
    <div key="tail">
      {label("Tail")}
      {createPortal(<div>{label("Sibling")}</div>, overlay)}
    </div>
  );
  return (
    <main style={{ margin: 24, fontFamily: "Inter", display: "grid", gap: 16 }}>
      <button data-testid="swap" aria-label="Reorder the document" onClick={() => setReversed(value => !value)}
        style={{ position: "absolute", top: 8, right: 8, width: 18, height: 18 }}>
        <svg aria-hidden="true" viewBox="0 0 16 16" fill="none" stroke="currentColor">
          <path d="M4 13V3m-3 3 3-3 3 3m5-3v10m-3-3 3 3 3-3" />
        </svg>
      </button>
      {reversed ? [tail, owner] : [owner, tail]}
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<Scene />);
