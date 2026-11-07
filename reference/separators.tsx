import * as React from "react";
import { Button } from "./generated/components/button";
import { Separator } from "./generated/components/separator";

const row = { display: "flex", alignItems: "center", gap: 12 } as const;
const block = { width: 64, height: 24, background: "var(--muted)", borderRadius: 4 } as const;

export function Separators({ style, theme }) {
  const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light";
  const [orientation, setOrientation] = React.useState<"horizontal" | "vertical">("horizontal");
  const [marker, setMarker] = React.useState<"default" | "horizontal" | "absent">("default");
  const override = marker === "default" ? {} : { "data-orientation": marker === "absent" ? null : marker };
  const [activations, setActivations] = React.useState(0);
  return (
    <main className={`style-${style} ${mode === "dark" ? "dark" : ""}`} style={{
      ...theme(mode), width: 480, height: 340, padding: 24, display: "flex", flexDirection: "column",
      gap: 16, background: "var(--background)", color: "var(--foreground)",
    }}>
      <h1 style={{ fontSize: 16, lineHeight: "24px", fontWeight: 500 }}>Separators</h1>
      <Separator data-testid="default" aria-label="Default divider"/>
      <div style={row}>
        <div style={block}/>
        <Separator data-testid="intrinsic" orientation="vertical"/>
        <div data-testid="intrinsic-sibling" style={{ ...block, height: 32 }}/>
      </div>
      <div dir="rtl" style={{ ...row, width: 180, height: 48 }}>
        <div style={{ ...block, width: 40 }}/>
        <Separator data-testid="rtl" orientation="vertical"/>
        <div data-testid="rtl-sibling" style={{ ...block, width: 80 }}/>
      </div>
      <div style={{ ...row, gap: 24 }}>
        <div style={{ ...row, alignItems: "flex-start", width: 176, height: 41 }}>
          <Separator data-testid="live" aria-label="Live divider" orientation={orientation} {...override}/>
        </div>
        <div style={{ display: "flex", flexDirection: "column", width: 40, height: 41 }}>
          <Separator data-testid="column" orientation="vertical"/>
        </div>
      </div>
      <Separator data-testid="presentation" role="presentation"
        style={{ width: 96, height: 3, background: "var(--foreground)" }}/>
      <div style={row}>
        <Button data-testid="rotate" onClick={() => setOrientation(o => o === "horizontal" ? "vertical" : "horizontal")}>Rotate</Button>
        <Button data-testid="override" onClick={() => setMarker(v => v === "default" ? "horizontal" : v === "horizontal" ? "absent" : "default")}>Override marker</Button>
        <Separator data-testid="authored" role="button" aria-label="Custom divider"
          render={<button type="button" data-slot="custom-divider"/>}
          style={{ display: "flex", alignItems: "center", justifyContent: "center", width: 128, height: 32,
            borderRadius: 6, background: "var(--muted)", fontSize: 14, lineHeight: "20px" }}
          onClick={() => setActivations(v => v + 1)}>Custom divider</Separator>
        <Button data-testid="after">Done</Button>
      </div>
      <output data-testid="activations" style={{ display: "none" }}>{activations}</output>
    </main>
  );
}
