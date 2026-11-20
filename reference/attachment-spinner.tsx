import { createRoot } from "react-dom/client"
import { Attachment, AttachmentContent, AttachmentMedia, AttachmentTitle } from "./generated/components/attachment"
import { Spinner } from "./generated/components/spinner"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const query = new URLSearchParams(location.search)
installDocumentTheme(query.get("style") ?? "nova", query.get("mode") ?? "light")
const composition = query.get("composition")
const sizes = ["default", "sm", "xs"] as const

function Scene() {
  return <main style={{ padding: 24, display: "grid", gap: 20 }}>
    {(["horizontal", "vertical"] as const).map(orientation =>
      <div key={orientation} style={{ display: "flex", alignItems: "start", gap: 16 }}>
        {sizes.map(size => {
          const spinner = <Spinner style={composition === "authored" ? { width: 18, height: 20 } : undefined} />
          return <Attachment key={size} data-testid={orientation[0] + "-" + size} size={size}
            orientation={orientation} style={orientation === "horizontal" ? { width: 264 } : undefined}>
            <AttachmentMedia>{composition === "wrapped" ? <div>{spinner}</div> : spinner}</AttachmentMedia>
            <AttachmentContent><AttachmentTitle>Report.pdf</AttachmentTitle></AttachmentContent>
          </Attachment>
        })}
      </div>
    )}
  </main>
}

createRoot(document.getElementById("root")!).render(<Scene />)
