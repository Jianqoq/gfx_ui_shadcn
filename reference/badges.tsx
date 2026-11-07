import * as React from "react";
import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { installDocumentTheme } from "./document-theme";
import literalCases from "../tests/fixtures/badge-literal-cases.json";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");
const variants = ["default", "secondary", "destructive", "outline", "ghost", "link"] as const;
const row = { display: "flex", alignItems: "flex-start", gap: 16 } as const;
const label = (id: string, value: string) => <span data-testid={id}>{value}</span>;

function Icon({ id, edge }: { id: string; edge?: "inline-start" | "inline-end" }) {
  return (
    <svg data-testid={id} data-icon={edge} viewBox="0 0 24 24" fill="currentColor">
      <path d="M12 2 22 12 12 22 2 12z" />
    </svg>
  );
}

function Scene() {
  const [clicks, setClicks] = React.useState(0);
  const [mark, setMark] = React.useState(true);
  const [invalid, setInvalid] = React.useState(true);
  const [variant, setVariant] = React.useState<"outline" | "destructive">("outline");
  const switchState = () => {
    setMark(value => !value);
    setInvalid(value => !value);
    setVariant(value => value === "outline" ? "destructive" : "outline");
  };
  React.useLayoutEffect(() => {
    (window as any).switchBadgeState = switchState;
  }, []);
  return (
    <main style={{
      width: 860, height: 360, padding: 24, display: "flex",
      flexDirection: "column", gap: 22, background: "var(--background)", color: "var(--foreground)",
    }}>
      <div style={row}>
        {variants.map(variant => (
          <Badge variant={variant} key={variant} data-testid={`span-${variant}`}>
            {label(`span-${variant}-label`, variant)}
          </Badge>
        ))}
      </div>
      <div style={row}>
        {variants.map(variant => (
          <Badge variant={variant} key={variant} data-testid={`link-${variant}`}
            render={(props, state) => (
              <a {...props} href={`#${variant}`} data-render-state={state.variant}
                onClick={event => { event.preventDefault(); setClicks(value => value + 1); }} />
            )}
          >{label(`link-${variant}-label`, variant)}</Badge>
        ))}
      </div>
      <div style={row}>
        <Badge data-testid="plain">{label("plain-label", "Verified")}</Badge>
        <Badge data-testid="unmarked"><Icon id="unmarked-icon" />{label("unmarked-label", "Verified")}</Badge>
        <Badge data-testid="leading"><Icon id="leading-icon" edge="inline-start" />{label("leading-label", "Verified")}</Badge>
        <Badge data-testid="trailing">{label("trailing-label", "Verified")}<Icon id="trailing-icon" edge="inline-end" /></Badge>
        <Badge data-testid="both"><Icon id="both-start" edge="inline-start" />{label("both-label", "Verified")}<Icon id="both-end" edge="inline-end" /></Badge>
        <Badge data-testid="rtl" dir="rtl"><Icon id="rtl-icon" edge="inline-start" />{label("rtl-label", "Verified")}</Badge>
      </div>
      <div style={row}>
        <Badge data-testid="invalid" variant="destructive" tabIndex={0} aria-invalid="true">
          {label("invalid-label", "Invalid")}
        </Badge>
        <Badge data-testid="placeholder" variant="outline" render={<a />}>
          {label("placeholder-label", "Placeholder")}
        </Badge>
        <div style={{ display: "flex", color: "#315c91" }}>
          <Badge data-testid="inherited" variant="ghost">
            {label("inherited-label", "Inherited")}
          </Badge>
        </div>
        <Badge data-testid="live" variant={variant} aria-invalid={invalid || undefined}
          style={{ "--radius": variant === "destructive" ? "3px" : undefined } as React.CSSProperties}>
          <span data-testid="live-marker" data-icon={mark ? "inline-end" : undefined} style={{ display: "none" }} />
          {label("live-label", "Live")}
        </Badge>
        <Badge data-testid="clipped" variant="outline" style={{ width: 80 }}>
          {label("clipped-label", "No wrapping here")}
        </Badge>
      </div>
      <div style={row}>
        <Badge data-testid="custom" variant="ghost" render={<button type="button" />}
          onClick={() => setClicks(value => value + 1)}>
          {label("custom-label", "Custom button")}
        </Badge>
        <Badge data-testid="decoration" variant="link"
          style={{ width: 365, position: "relative", justifyContent: "flex-start" }}>
          {label("decoration-direct", "Direct")}
          <span style={{ color: "#ca3658", textDecorationLine: "none" }}>
            <span style={{ display: "block" }} data-testid="decoration-nested">Nested</span>
          </span>
          <span style={{ display: "inline-block" }} data-testid="decoration-blockified">
            Blockified
          </span>
          <span>
            <span style={{ display: "inline-block" }} data-testid="decoration-atomic">Atomic</span>
          </span>
          <span style={{ position: "absolute", left: 240, top: 2 }} data-testid="decoration-absolute">
            Absolute
          </span>
        </Badge>
      </div>
      <div data-literal-row style={row}>
        {literalCases.map(({ id, label, icon }) => (
          <Badge data-testid={id} key={id}>
            {icon && <Icon id={`${id}-icon`} edge="inline-start" />}{label}
          </Badge>
        ))}
      </div>
      <output data-testid="state" hidden>{clicks}</output>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<Scene />);
