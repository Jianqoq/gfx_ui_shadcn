import * as React from "react";
import { Button } from "./generated/components/button";
import { Skeleton } from "./generated/components/skeleton";
import { Spinner } from "./generated/components/spinner";

type Props = { style: string; mode: string; tokens: Record<string, string> };

export function LoadingComposition({ style, mode, tokens }: Props) {
  const [count, setCount] = React.useState(0);
  const [changed, setChanged] = React.useState(false);
  const control = { width: 120, height: 32 };
  const swatch = { position: "absolute", top: 16, width: 20, height: 16 } as const;
  return (
    <main className={`style-${style} ${mode === "dark" ? "dark" : ""}`}
      style={{ ...tokens, width: 360, height: 220, padding: 24, display: "flex",
        flexDirection: "column", alignItems: "flex-start", gap: 18,
        background: "var(--background)", color: "var(--foreground)" }}>
      <div style={{ height: 32, display: "flex", gap: 8 }}>
        <Button size="sm" style={control} data-testid="sample">Sample frame</Button>
        <Button size="sm" style={control} data-testid="recolor" onClick={() => setChanged(x => !x)}>
          Change color
        </Button>
      </div>
      <Skeleton data-testid="skeleton" style={{ position: "relative", display: "flex",
        width: 152, height: 48, padding: 8, gap: 8, alignItems: "center" }}>
        <Button size="sm" data-testid="retry" style={{ width: 58, height: 24 }}
          aria-label={count ? `Retry (${count})` : "Retry"} onClick={() => setCount(x => x + 1)}>
          Retry
        </Button>
        <div data-testid="swatch" style={{ width: 24, height: 24, flexShrink: 0, background: "#1b6e61" }}/>
        <div data-testid="overlap" style={{ ...swatch, left: 90, background: "#e05828" }}/>
        <div data-testid="spill" style={{ ...swatch, left: 144, background: "#265ec3" }}/>
      </Skeleton>
      <div style={{ width: 42, height: 26, display: "flex", color: changed ? "#ea5738" : "#255ec3" }}>
        <Spinner data-testid="spinner" style={{ minWidth: 0 }}/>
        <div data-testid="fixed" style={{ width: 32, height: 12, flexShrink: 0, background: "var(--muted)" }}/>
      </div>
    </main>
  );
}
