import { useLayoutEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "./generated/components/tooltip";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const query = new URLSearchParams(location.search);
const axis = (query.get("axis") ?? "none") as "none" | "x" | "y" | "both";
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light");

function Scene() {
  const [clip, setClip] = useState<[number, number]>([100, 160]);
  const [pinned, setPinned] = useState(false);
  useLayoutEffect(() => {
    Object.assign(window, { setTooltipClip: setClip });
  }, []);
  return (
    <TooltipProvider delay={0} closeDelay={250}>
      <Tooltip trackCursorAxis={axis} open={pinned} onOpenChange={open => { if (open) setPinned(true); }}>
        <div style={{ position: "absolute", left: clip[0], top: clip[1], width: 350, height: 190, overflow: "hidden" }}>
          <TooltipTrigger data-testid="trigger" style={{
            position: "absolute", left: 140 - clip[0], top: 180 - clip[1],
            width: 220, height: 70, background: "var(--secondary)", borderRadius: 8,
          }}>Cursor target</TooltipTrigger>
        </div>
        <TooltipContent data-testid="popup"><span data-testid="caption">Retained cursor content</span></TooltipContent>
      </Tooltip>
    </TooltipProvider>
  );
}

createRoot(document.getElementById("root")!).render(<Scene />);
