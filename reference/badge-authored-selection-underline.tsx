import { createRoot } from "react-dom/client";
import { Badge } from "./generated/components/badge";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");
createRoot(document.getElementById("root")!).render(
  <main style={{ padding: 24, display: "grid", gap: 16, justifyItems: "start", fontFamily: "Inter" }}>
    <style>{`
      [data-testid]::selection { background: rgb(0,105,202); color: rgb(220,40,80);
        text-decoration: underline 2px rgb(240,140,0); text-decoration-skip-ink: none;
      }
      [data-testid="offset-2"]::selection { text-underline-offset: 2px; }
      [data-testid="offset-4"]::selection { text-underline-offset: 4px; }
      [data-testid="existing"]::selection { text-underline-offset: 4px; }
      [data-testid="overlap"]::selection { text-underline-offset: 1px; }
    `}</style>
    {["automatic", "offset-2", "offset-4", "existing", "overlap"].map(id => (
      <Badge key={id} variant="outline" style={{ height: 28 }}>
        <span data-testid={id} style={{
          color: "rgb(24,113,73)", fontSize: 12, lineHeight: "16px",
          textDecoration: (id === "existing" || id === "overlap") ? "underline 1px rgb(90,30,240)" : undefined,
          textUnderlineOffset: (id === "existing" || id === "overlap") ? "1px" : undefined,
        }}>
          {"MMM MMM MMM"}<span data-baseline="" style={{display: "inline-block", width: 0, height: 0}} />
        </span>
      </Badge>
    ))}
  </main>,
);
