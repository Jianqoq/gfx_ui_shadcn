import * as React from "react";
import { Button } from "./generated/components/button";
import {
  Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter,
} from "./generated/components/card";

export function SpacingDemo({ node, prefix }) {
  const [spacing, setSpacing] = React.useState(null);
  const id = name => prefix + "-spacing-" + name;
  const inset = "var(--card-spacing)";
  const bleed = "calc(-1 * var(--card-spacing))";
  return (
    <div
      data-testid={id("scene")}
      style={{ display: "flex", flexDirection: "column", gap: 16, width: node.width }}
    >
      <div data-testid={id("controls")} style={{ display: "flex", gap: 6 }}>
        {[null, ...node.presets].map(value => (
          <Button
            data-testid={id(value ?? "theme")}
            key={value ?? "theme"}
            variant="outline"
            size="sm"
            onClick={() => setSpacing(value)}
          >
            {value === null ? "Theme" : value + "px"}
          </Button>
        ))}
      </div>
      <Card
        data-testid={id("card")}
        size={prefix === "dark" ? "sm" : "default"}
        style={{ "--card-spacing": spacing === null ? undefined : spacing + "px" }}
      >
        <CardHeader data-testid={id("header")} className="border-b">
          <CardTitle data-testid={id("title")}>{node.title}</CardTitle>
          <CardDescription data-testid={id("description")}>{node.description}</CardDescription>
        </CardHeader>
        <CardContent data-testid={id("content")} style={{ marginBottom: bleed }}>
          <div
            data-testid={id("sheet")}
            style={{
              background: "var(--muted)", marginInline: bleed,
              paddingBlock: 12, paddingInline: inset,
            }}
          >
            <p data-testid={id("body")}>{node.body}</p>
          </div>
        </CardContent>
        <CardFooter data-testid={id("footer")} className="border-t justify-end">
          <Button data-testid={id("accept")} size="sm">{node.accept}</Button>
        </CardFooter>
      </Card>
    </div>
  );
}
