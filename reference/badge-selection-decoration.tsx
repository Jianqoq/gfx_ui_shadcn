import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");

createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 24, display: "grid", gap: 16, justifyItems: "start", fontFamily: "Inter" }}>
    <style>{`
      [data-decoration]::selection { background: rgb(0,105,202); color: rgb(220,40,80); }
      [data-decoration="transparent"]::selection { color: transparent; }
    `}</style>
    {["current", "authored", "transparent"].map(id => (
      <Badge key={id} variant="outline">
        <span data-testid={id} data-decoration={id} style={{
          color: "rgb(24,113,73)", fontSize: 12, lineHeight: "16px",
          textDecoration: "underline 2px",
          textDecorationColor: id === "authored" ? "rgb(90,30,240)" : "currentColor",
          textUnderlineOffset: 2,
        }}>MMM MMM MMM</span>
      </Badge>
    ))}
  </main>,
);
