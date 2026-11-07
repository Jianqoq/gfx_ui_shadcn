import * as React from "react";
import { Button } from "./generated/components/button";
import {
  Card, CardHeader, CardTitle, CardDescription, CardAction, CardContent, CardFooter,
} from "./generated/components/card";

export function CardStructure({ style, theme }) {
  const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light";
  const [step, setStep] = React.useState(0);
  const [activations, setActivations] = React.useState(0);
  const small = step !== 0;
  const marker = small ? {} : { "data-slot": undefined };
  const size = small ? {} : { "data-size": undefined };
  return (
    <main className={`style-${style} ${mode === "dark" ? "dark" : ""}`} style={{
      ...theme(mode), width: 420, height: 400, padding: 24, display: "flex",
      alignItems: "flex-start", flexDirection: "column", gap: 16,
      background: "var(--background)", color: "var(--foreground)",
    }}>
      <Button data-testid="cycle" variant="outline" size="sm" onClick={() => setStep(n => (n + 1) % 3)}>
        Cycle card
      </Button>
      <Card data-testid="card" size="sm" {...size} style={{ width: 352 }}>
        <CardHeader data-testid="header">
          <CardTitle data-testid="title">Saved workspace</CardTitle>
          <CardDescription data-testid="description" {...marker}>Resume your review</CardDescription>
          <CardAction data-testid="action" {...marker}>
            <Button data-testid="details" size="sm" variant="outline"
              onClick={() => setActivations(n => n + 1)}>Details</Button>
          </CardAction>
        </CardHeader>
        <CardContent data-testid="content">
          <div data-testid="body">One active replay</div>
        </CardContent>
        <CardFooter data-testid="footer" {...marker} style={step === 1 ? undefined : { display: "none" }}>
          <Button data-testid="continue" size="sm">Continue</Button>
        </CardFooter>
      </Card>
      <output data-testid="activations" style={{ display: "none" }}>{activations}</output>
    </main>
  );
}
