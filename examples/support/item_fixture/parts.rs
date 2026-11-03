use super::*;
#[component(hierarchy:root {text})]
pub(super) struct Title {
    #[child]
    pub(super) root: ItemTitle,
    #[child]
    pub(super) text: Text,
}
#[component(hierarchy:root {text})]
pub(super) struct Description {
    #[child]
    pub(super) root: ItemDescription,
    #[child]
    pub(super) text: Text,
}
#[component(hierarchy:root {title description})]
pub(super) struct Content {
    #[child]
    pub(super) root: ItemContent,
    #[child]
    pub(super) title: Title,
    #[child]
    pub(super) description: DynSlot,
}
#[component(hierarchy:root {button})]
pub(super) struct Actions {
    #[child]
    pub(super) root: ItemActions,
    #[child]
    pub(super) button: DataAttributes<Button>,
}
#[component(hierarchy:root {left right})]
pub(super) struct Header {
    #[child]
    pub(super) root: ItemHeader,
    #[child]
    pub(super) left: Text,
    #[child]
    pub(super) right: Text,
}
#[component(hierarchy:root {left right})]
pub(super) struct Footer {
    #[child]
    pub(super) root: ItemFooter,
    #[child]
    pub(super) left: Text,
    #[child]
    pub(super) right: Text,
}
#[component(hierarchy:root)]
pub(super) struct Media {
    #[child]
    pub(super) root: DataAttributes<ItemMedia>,
}
#[component(hierarchy:root {header media content secondary {secondary_text} actions footer})]
pub(super) struct Row {
    #[child]
    pub(super) root: Item,
    #[child]
    pub(super) header: Header,
    #[child]
    pub(super) media: Media,
    #[child]
    pub(super) content: Content,
    #[child]
    pub(super) secondary: ItemContent,
    #[child]
    pub(super) secondary_text: Text,
    #[child]
    pub(super) actions: Actions,
    #[child]
    pub(super) footer: Footer,
}
#[component(hierarchy:root {group})]
pub(super) struct Page {
    #[child]
    pub(super) root: DataAttributes<Rect>,
    #[child]
    pub(super) group: ItemGroup,
}
#[component(hierarchy:root {content {title}})]
pub(super) struct Second {
    #[child]
    pub(super) root: Item,
    #[child]
    pub(super) content: ItemContent,
    #[child]
    pub(super) title: Title,
}
