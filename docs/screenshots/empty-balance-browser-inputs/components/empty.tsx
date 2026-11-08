import * as nova from "../nova/empty";
import * as vega from "../vega/empty";
export const Empty = new URLSearchParams(location.search).get("style")==="vega" ? vega.Empty : nova.Empty;
export const EmptyContent = new URLSearchParams(location.search).get("style")==="vega" ? vega.EmptyContent : nova.EmptyContent;
export const EmptyDescription = new URLSearchParams(location.search).get("style")==="vega" ? vega.EmptyDescription : nova.EmptyDescription;
export const EmptyHeader = new URLSearchParams(location.search).get("style")==="vega" ? vega.EmptyHeader : nova.EmptyHeader;
export const EmptyMedia = new URLSearchParams(location.search).get("style")==="vega" ? vega.EmptyMedia : nova.EmptyMedia;
export const EmptyTitle = new URLSearchParams(location.search).get("style")==="vega" ? vega.EmptyTitle : nova.EmptyTitle;
