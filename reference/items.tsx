import * as React from "react";
import {Plus} from "lucide-react";
import {Item, ItemGroup, ItemSeparator, ItemMedia, ItemContent, ItemTitle,
  ItemDescription, ItemActions, ItemHeader, ItemFooter} from "./generated/components/item";
import {Button} from "./generated/components/button";
import cover from "../tests/fixtures/item-cover.png";
import cases from "../tests/fixtures/item-cases.json";

export function Items({style, theme}) {
  const query = new URLSearchParams(location.search), mode = query.get("mode") ?? "light";
  const spec = cases.find(c => c.name === query.get("case")) ?? cases[0];
  const [small, setSmall] = React.useState(false);
  const [alternateMedia, setAlternateMedia] = React.useState(false);
  const [description, setDescription] = React.useState(spec.description !== false);
  const [actions, setActions] = React.useState(0);
  React.useEffect(() => {
    const change = event => {
      if (event.detail === "size") setSmall(v => !v);
      else if (event.detail === "description") setDescription(v => !v);
      else if (event.detail === "media") setAlternateMedia(v => !v);
      else throw new Error(event.detail);
    };
    window.addEventListener("item-change", change);
    return () => window.removeEventListener("item-change", change);
  }, []);
  const size = small ? "xs" : spec.size ?? "default";
  const media = alternateMedia ? "default" : spec.media ?? "icon";
  const title = spec.longTitle
    ? "This is a very long title which needs to be limited to a single line" : "New message";
  const copy = spec.longDescription
    ? "This long description tests the actual two line clamp and the ellipsis at the end of the second line. The remaining text must not increase the height of the item or escape its content area."
    : "An update is available.";
  const content = <>
    <ItemMedia variant={media} data-variant={spec.mediaAttribute ?? media} data-testid="media">
      {media === "image" || spec.imageChild
        ? <img alt="Cover" src={cover} data-testid="media-image"/>
        : <Plus className={spec.iconSize ? "size-5" : undefined} data-testid="media-icon"/>}
    </ItemMedia>
    <ItemContent data-testid="content">
      <ItemTitle data-testid="title">{title}</ItemTitle>
      {description && <ItemDescription hidden={spec.hiddenDescription} data-testid="description">
        {copy}
      </ItemDescription>}
    </ItemContent>
    {spec.secondContent && <ItemContent data-testid="secondary"><span>Updated</span></ItemContent>}
    {spec.actions !== false && <ItemActions data-testid="actions">
      <Button variant="ghost" size="sm" data-size={spec.buttonSizeAttribute}
        data-testid="action" onClick={() => setActions(v => v+1)}>Open</Button>
    </ItemActions>}
  </>;
  const shared = {size, variant:spec.variant ?? "default", "data-testid":"item",
    ...(spec.element ? {
      "aria-label":"Open item",
      render:<a href={spec.element === "link" ? "#item" : undefined}/>,
      onClick:spec.element === "link" ? event => {event.preventDefault(); setActions(v => v+1);} : undefined,
    } : {}),
  };
  return <main className={"style-"+style+(mode === "dark" ? " dark" : "")}
    style={{...theme(mode), width:760, height:540, padding:24,
      background:"var(--background)", color:"var(--foreground)"}}>
    <div data-slot={spec.dropdown ? "dropdown-menu-content" : undefined}>
      <ItemGroup data-testid="group" style={{width:spec.width ?? 480}}>
        {spec.standalone ? <>
          <ItemMedia data-testid="media"><Plus/></ItemMedia>
          <ItemContent data-testid="content"><ItemTitle data-testid="title">New message</ItemTitle>
            <ItemDescription data-testid="description">An update is available.</ItemDescription>
          </ItemContent>
          <ItemActions data-testid="actions"><Button size="sm">Open</Button></ItemActions>
          <ItemHeader data-testid="header">Header</ItemHeader>
          <ItemFooter data-testid="footer">Footer</ItemFooter>
        </> : <>
          <Item {...shared}>
            {spec.header && <ItemHeader data-testid="header"><span>Details</span><span>Today</span></ItemHeader>}
            {content}
            {spec.footer && <ItemFooter data-testid="footer"><span>More information</span><span>Now</span></ItemFooter>}
          </Item>
          {spec.groupSize && <>
            <ItemSeparator data-testid="separator"/>
            <Item size={spec.groupSize} data-testid="second-item"><ItemContent>
              <ItemTitle>Another item</ItemTitle>
            </ItemContent></Item>
          </>}
        </>}
      </ItemGroup>
    </div>
    <output data-testid="activation-count" style={{display:"none"}}>{actions}</output>
  </main>;
}
