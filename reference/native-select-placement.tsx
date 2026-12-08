import { createRoot } from "react-dom/client"
import { installDocumentTheme } from "./document-theme"
import { NativeSelects } from "./native-selects"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
installDocumentTheme(style, params.get("mode") ?? "light")
createRoot(document.getElementById("root")!).render(<NativeSelects style={style} theme={() => ({})} />)
