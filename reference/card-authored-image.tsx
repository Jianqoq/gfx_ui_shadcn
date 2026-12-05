import { useState } from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "./generated/components/card"
import { THEMES } from "../upstream/themes"
import "./generated/reference.css"

const mode = new URLSearchParams(location.search).get("mode") === "dark" ? "dark" : "light"
const variables = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(variables).map(([key, value]) => [`--${key}`, value]))
const image = "data:image/svg+xml," + encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="84" height="32"><rect width="84" height="32" fill="#4287c8"/></svg>',
)
const mediaStyle = { width: 84, height: 32, marginLeft: 24, background: "#4287c8" } as const

function Fixture() {
  const [step, setStep] = useState(0)
  const [opens, setOpens] = useState(0)
  const small = step > 1
  const isImage = step % 2 === 0
  return <main className={mode === "dark" ? "dark" : ""} style={{
    ...theme, minHeight: "100vh", position: "relative", backgroundColor: "var(--background)",
    color: "var(--foreground)",
  }}>
    <Button data-testid="cycle" variant="outline" size="sm" style={{ position: "absolute", left: 24, top: 20 }}
      onClick={() => setStep(step => (step + 1) % 4)}>Change image</Button>
    <Card data-testid="card" size={small ? "sm" : "default"}
      style={{ position: "absolute", left: 24, top: 66, width: small ? 150 : 194 }}>
      {isImage
        ? <img data-testid="media" alt="Workspace cover" src={image} style={mediaStyle}/>
        : <div data-testid="media" style={mediaStyle}/>}
      <CardHeader data-testid="header">
        <CardTitle data-testid="title">Profile</CardTitle>
        <CardDescription data-testid="description">Settings</CardDescription>
        <CardAction data-testid="action">
          <Button data-testid="details" size="sm" variant="outline"
            onClick={() => setOpens(count => count + 1)}>Open</Button>
        </CardAction>
      </CardHeader>
      <CardContent data-testid="content">
        <div style={{ height: 16 }}/>
      </CardContent>
      <CardFooter data-testid="footer">
        <Button data-testid="done" size="sm">Done</Button>
      </CardFooter>
      <img data-testid="tail" alt="Workspace footer" src={image} style={mediaStyle}/>
    </Card>
    <output data-testid="opens" hidden>{opens}</output>
  </main>
}

createRoot(document.getElementById("root")!).render(<Fixture />)
