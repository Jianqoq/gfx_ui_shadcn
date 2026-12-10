use std::borrow::Cow;

/// Native text entry modes for the official Input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputType {
    #[default]
    Text,
    /// Free-form search with an inline clear affordance and Escape handling.
    Search,
    /// Comma-separated address lists are accepted when multiple is true.
    Email {
        multiple: bool,
    },
    Url,
    /// Phone numbers remain free-form unless the application validates them.
    Telephone,
}

impl InputType {
    pub(super) fn assigned_value(self, text: &str) -> Cow<'_, str> {
        if self == Self::Url {
            Cow::Borrowed(trimmed(text))
        } else {
            self.edited_value(text)
        }
    }

    pub(super) fn edited_value(self, text: &str) -> Cow<'_, str> {
        match self {
            Self::Email { multiple: true } => {
                if text.split(',').any(|address| address != trimmed(address)) {
                    Cow::Owned(text.split(',').map(trimmed).collect::<Vec<_>>().join(","))
                } else {
                    Cow::Borrowed(text)
                }
            }
            Self::Email { multiple: false } => Cow::Borrowed(trimmed(text)),
            Self::Text | Self::Search | Self::Url | Self::Telephone => Cow::Borrowed(text),
        }
    }

    pub(crate) fn mismatch(self, text: &str) -> Option<&'static str> {
        if text.is_empty() {
            return None;
        }
        match self {
            Self::Email { multiple: false } if !email(text) => Some("Enter an email address"),
            Self::Email { multiple: true } if !text.split(',').all(email) => {
                Some("Enter email addresses separated by commas")
            }
            Self::Url if url::Url::parse(text).is_err() => Some("Enter an absolute URL"),
            _ => None,
        }
    }
}

fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\u{000c}'])
}

fn email(address: &str) -> bool {
    let Some((local, domain)) = address.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && local
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".!#$%&'*+-/=?^_`{|}~".contains(&byte))
        && domain.split('.').all(|label| {
            let bytes = label.as_bytes();
            !bytes.is_empty()
                && bytes.len() <= 63
                && bytes[0].is_ascii_alphanumeric()
                && bytes[bytes.len() - 1].is_ascii_alphanumeric()
                && bytes
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
        })
}
