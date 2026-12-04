import * as React from "react"
import { createRoot } from "react-dom/client"
import { Badge } from "./generated/components/badge"
import { Button } from "./generated/components/button"
import { Card, CardDescription, CardHeader, CardTitle } from "./generated/components/card"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
const links = query.has("links")
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
document.documentElement.dir = query.get("direction") ?? "ltr"
document.body.style.backgroundColor = "var(--background)"

function InlineWidgets() {
  const [count, setCount] = React.useState(0)
  return (
    <main style={{ padding: 24 }} data-activations={count}>
      <Card data-testid="card" style={{ width: "100%" }}>
        <CardHeader>
          <CardTitle data-testid="title">
            {"Market is "}<Badge data-testid="badge">Active</Badge>{" and updating"}
          </CardTitle>
          <CardDescription data-testid="description">
            {links && <><a href="#before">Before</a>{" "}</>}
            {"Choose "}<Button data-testid="apply" size="xs" onClick={() => setCount(count + 1)}>Apply</Button>{" to continue"}
            {links && <>{" "}<a href="#after">After</a></>}
          </CardDescription>
        </CardHeader>
      </Card>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<InlineWidgets />)
