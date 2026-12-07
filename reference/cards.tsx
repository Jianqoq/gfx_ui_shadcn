import * as React from "react";
import {
  Card, CardHeader, CardTitle, CardDescription, CardAction, CardContent, CardFooter,
} from "./generated/components/card";
import { Button } from "./generated/components/button";
import { SpacingDemo } from "./card-spacing";
import cases from "../tests/fixtures/card-cases.json";
import rasterCases from "../tests/fixtures/card-raster-cases.json";

const parts = {
  card: Card, header: CardHeader, title: CardTitle, description: CardDescription,
  action: CardAction, content: CardContent, footer: CardFooter,
};
const image = "data:image/svg+xml," + encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="472" height="40"><rect width="472" height="40" fill="#5096c8"/></svg>',
);

function activateLink(event) {
  event.preventDefault();
  const panel = event.currentTarget.closest("[data-card-inline-panel]");
  panel.dataset.activations = String(Number(panel.dataset.activations) + 1);
}

function Inline({ nodes, prefix }) {
  return nodes.map((piece, index) => {
    if (typeof piece === "string") {
      return <React.Fragment key={index}>{piece}</React.Fragment>;
    }
    switch (piece.kind) {
      case "strong":
        return <strong key={index}><Inline nodes={piece.children} prefix={prefix} /></strong>;
      case "break":
        return <br key={index} />;
      case "link":
        return (
          <a
            key={index}
            data-testid={prefix + "-" + piece.id}
            data-card-anchor=""
            href={piece.href ?? undefined}
            onClick={piece.href == null ? undefined : activateLink}
          >
            <Inline nodes={piece.children} prefix={prefix} />
          </a>
        );
      default:
        throw new Error("Unknown Card inline fixture " + piece.kind);
    }
  });
}

function ContainerDemo({ node, prefix }) {
  const [padding, setPadding] = React.useState(null);
  const id = name => prefix + "-query-" + name;
  return (
    <div data-testid={id("scene")} style={{ display: "flex", flexDirection: "column", gap: 16, width: node.width }}>
      <style>{`
        .card-query-marker { background: #64748b; }
        @container card-header (inline-size >= ${node.breakpoint}px) {
          .card-query-marker { background: #16a34a; }
        }
      `}</style>
      <div data-testid={id("controls")} style={{ display: "flex", gap: 6 }}>
        <Button data-testid={id("theme")} variant="outline" size="sm" onClick={() => setPadding(null)}>Theme padding</Button>
        <Button data-testid={id("compact")} variant="outline" size="sm" onClick={() => setPadding(node.padding)}>{node.padding}px padding</Button>
      </div>
      <Card data-testid={id("card")}>
        <CardHeader data-testid={id("header")} style={padding === null ? undefined : { paddingInline: padding }}>
          <CardTitle data-testid={id("title")}>{node.title}</CardTitle>
          <CardAction data-testid={id("action")}>
            <div data-testid={id("marker")} className="card-query-marker" style={{ width: 24, height: 20 }} />
          </CardAction>
        </CardHeader>
      </Card>
    </div>
  );
}

function Node({ node, prefix }) {
  const { kind, id, children = [], text, size, spacing, border, hidden, height, width, slot, dataSize, dir, gap, font, marginLeft } = node;
  if (kind === "raw-text") return text;
  if (kind === "spacing-demo") return <SpacingDemo node={node} prefix={prefix} />;
  if (kind === "container-demo") return <ContainerDemo node={node} prefix={prefix} />;

  const common = {
    "data-testid": prefix + "-" + id,
    dir,
    style: {
      ...(hidden ? { display: "none" } : {}),
      ...(height !== undefined ? { height } : {}),
      ...(width !== undefined ? { width } : {}),
      ...(marginLeft !== undefined ? { marginLeft } : {}),
      ...(gap !== undefined ? { gap } : {}),
      ...(font !== undefined ? { fontFamily: font } : {}),
      ...(spacing !== undefined ? { "--card-spacing": spacing + "px" } : {}),
    },
  };
  if (kind === "text") return <div {...common} style={{ ...common.style, whiteSpace: "pre-line" }}>{text}</div>;
  if (kind === "image") return <img {...common} alt="" src={image} style={{ ...common.style, width: "100%" }} />;
  if (kind === "button") return <Button {...common} size="sm">{text}</Button>;
  if (kind === "inline") return <p {...common}><Inline nodes={node.inline} prefix={prefix} /></p>;

  const Part = parts[kind] || "div";
  return (
    <Part
      {...common}
      size={size}
      {...(slot !== undefined ? { "data-slot": slot } : {})}
      {...(dataSize !== undefined ? { "data-size": dataSize } : {})}
      className={border ? (kind === "header" ? "border-b" : "border-t") : undefined}
    >
      {node.inline && <Inline nodes={node.inline} prefix={prefix} />}
      {children.map(child => <Node key={child.id} node={child} prefix={prefix} />)}
    </Part>
  );
}

export function Cards({ style, theme }) {
  const group = new URLSearchParams(location.search).get("group") || "composition";
  return (
    <div style={{ display: "flex", width: 1040, minHeight: 1000 }}>
      {["light", "dark"].map(mode => (
        <section
          key={mode}
          className={"style-" + style + (mode === "dark" ? " dark" : "")}
          {...(["inline", "direction"].includes(group) ? {
            "data-card-inline-panel": "",
            "data-activations": "0",
            "data-testid": mode + "-" + group + "-panel",
          } : {})}
          style={{
            ...theme(mode), width: "50%", padding: 24, background: "var(--background)",
            color: "var(--foreground)", fontSize: 14, lineHeight: "20px",
            display: "flex", flexDirection: "column", gap: 24,
          }}
        >
          <h2 style={{ fontSize: 16, lineHeight: "24px", fontWeight: 500 }}>Card · {group}</h2>
          {(group === "raster" ? rasterCases : cases[group]).map(node => <Node key={node.id} node={node} prefix={mode} />)}
        </section>
      ))}
    </div>
  );
}
