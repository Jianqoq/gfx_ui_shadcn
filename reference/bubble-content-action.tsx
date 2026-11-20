import * as React from "react";
import { createRoot } from "react-dom/client";
import { Bubble, BubbleContent } from "./generated/components/bubble";
import { installDocumentTheme } from "./document-theme";
import "./generated/reference.css";

const params = new URLSearchParams(location.search);
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light");
const variants = ["default", "secondary", "muted", "tinted", "outline", "ghost", "destructive"] as const;

function activate(e: React.MouseEvent<HTMLElement>) {
  e.preventDefault();
  const element = e.currentTarget;
  element.dataset.activations = String(Number(element.dataset.activations ?? 0) + 1);
}

function ActionMatrix() {
  return (
    <main style={{
      width: 800, minHeight: 640, padding: 28, display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 22,
      background: "var(--background)", color: "var(--foreground)", alignContent: "start",
    }}>
      {variants.flatMap(variant => [
        <Bubble key={variant + "-passive"} variant={variant}>
          <BubbleContent data-testid={variant + "-passive"}>Reply to this message</BubbleContent>
        </Bubble>,
        <Bubble key={variant + "-button"} variant={variant}>
          <BubbleContent
            render={<button type="button" onClick={activate} />}
            data-testid={variant + "-button"}
          >Reply to this message</BubbleContent>
        </Bubble>,
        <Bubble key={variant + "-link"} variant={variant}>
          <BubbleContent
            render={<a href="#message" onClick={activate} />}
            data-testid={variant + "-link"}
          >Reply to this message</BubbleContent>
        </Bubble>,
      ])}
      <Bubble>
        <BubbleContent render={<button type="button" disabled onClick={activate} />} data-testid="disabled-button">
          Reply to this message
        </BubbleContent>
      </Bubble>
      <Bubble>
        <BubbleContent render={<a />} data-testid="placeholder-link">Reply to this message</BubbleContent>
      </Bubble>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(<ActionMatrix />);
