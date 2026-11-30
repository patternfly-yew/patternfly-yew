//! Modal
//!
//! The modal is composed in the same way as the PatternFly React (v6) modal: [`Modal`] renders
//! the modal box, and the content is composed from [`ModalHeader`], [`ModalBody`], and
//! [`ModalFooter`].
//!
//! ## Example
//!
//! ```rust
//! use yew::prelude::*;
//! use patternfly_yew::prelude::*;
//!
//! #[function_component(Example)]
//! fn example() -> Html {
//!     html!(
//!         <Bullseye plain=true>
//!             <Modal variant={ModalVariant::Medium} aria_labelledby="example-modal-title">
//!                 <ModalHeader
//!                     title="Example modal"
//!                     title_id="example-modal-title"
//!                     description="Some more context about this modal"
//!                 />
//!                 <ModalBody>
//!                     <p>{ "The modal body can contain text, a form, any nested html will work." }</p>
//!                 </ModalBody>
//!                 <ModalFooter>
//!                     <Button variant={ButtonVariant::Primary}>{ "Confirm" }</Button>
//!                 </ModalFooter>
//!             </Modal>
//!         </Bullseye>
//!     )
//! }
//! ```
//!
//! ## Migrating from the previous API
//!
//! Previously, the [`Modal`] component had the properties `title`, `description`, and `footer`,
//! and wrapped each child in a modal body element. Those properties got removed, use
//! [`ModalHeader`], [`ModalBody`], and [`ModalFooter`] instead.

use crate::ouia;
use crate::prelude::{Button, ButtonVariant, Icon, use_backdrop, use_id};
use crate::utils::{Ouia, OuiaComponentType, OuiaSafe};
use yew::prelude::*;
use yew_hooks::{use_click_away, use_event_with_window};

const OUIA: Ouia = ouia!("ModalContent");

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum ModalVariant {
    #[default]
    None,
    Small,
    Medium,
    Large,
}

impl ModalVariant {
    pub fn as_classes(&self) -> Classes {
        match self {
            ModalVariant::None => classes!(),
            ModalVariant::Small => classes!("pf-m-sm"),
            ModalVariant::Medium => classes!("pf-m-md"),
            ModalVariant::Large => classes!("pf-m-lg"),
        }
    }
}

/// Properties for [`Modal`]
#[derive(Clone, PartialEq, Properties)]
pub struct ModalProperties {
    /// The content of the modal, see [`ModalHeader`], [`ModalBody`], and [`ModalFooter`].
    #[prop_or_default]
    pub children: Html,

    #[prop_or_default]
    pub variant: ModalVariant,

    /// Additional classes for the modal box
    #[prop_or_default]
    pub class: Classes,

    /// The ID of the modal box. If none is provided, a random ID will be generated.
    #[prop_or_default]
    pub id: Option<AttrValue>,

    /// Accessible label of the modal, if there is no visible title.
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,

    /// ID of the element labelling the modal, e.g. the `title_id` of the [`ModalHeader`].
    ///
    /// If neither this nor `aria_label` is set, the modal box ID will be used.
    #[prop_or_default]
    pub aria_labelledby: Option<AttrValue>,

    /// ID of the element describing the modal, e.g. the `description_id` of the [`ModalHeader`].
    #[prop_or_default]
    pub aria_describedby: Option<AttrValue>,

    /// Called when the modal should be closed.
    #[prop_or_default]
    pub onclose: Option<Callback<()>>,

    /// Show the close button.
    ///
    /// NOTE: Other than PatternFly React, the close button isn't bound to the presence of the
    /// `onclose` callback, as the modal falls back to closing the backdrop.
    #[prop_or(true)]
    pub show_close: bool,

    /// Accessible label of the close button
    #[prop_or(AttrValue::from("Close"))]
    pub close_button_aria_label: AttrValue,

    /// Disable closing the modal when the escape key is pressed
    #[prop_or_default]
    pub disable_close_escape: bool,
    /// Disable closing the modal when the user clicks outside the modal
    #[prop_or_default]
    pub disable_close_click_outside: bool,

    /// OUIA Component id
    #[prop_or_default]
    pub ouia_id: Option<String>,
    /// OUIA Component Type
    #[prop_or(OUIA.component_type())]
    pub ouia_type: OuiaComponentType,
    /// OUIA Component Safe
    #[prop_or(OuiaSafe::TRUE)]
    pub ouia_safe: OuiaSafe,
}

/// Modal component
///
/// > A **modal** displays important information to a user without requiring them to navigate to a new page.
///
/// See: <https://www.patternfly.org/components/modal>
///
/// The content is composed using [`ModalHeader`], [`ModalBody`], and [`ModalFooter`]. Also see
/// the [module documentation](crate::components::modal) for an example.
///
/// Other than PatternFly React, the modal doesn't render its own backdrop. Use it with a
/// [`crate::prelude::BackdropViewer`], and center it using a [`crate::prelude::Bullseye`] with
/// `plain=true`. Otherwise the modal might overflow on small screens.
///
/// ## Properties
///
/// Defined by [`ModalProperties`].
///
/// ## Contexts
///
/// If the modal dialog is wrapped by a [`crate::prelude::BackdropViewer`] component and no
/// `onclose` callback is set, then it will automatically close the backdrop when the modal dialog
/// gets closed.
///
#[function_component(Modal)]
pub fn modal(props: &ModalProperties) -> Html {
    let ouia_id = use_memo(props.ouia_id.clone(), |id| {
        id.clone().unwrap_or(OUIA.generated_id())
    });
    let id = use_id(props.id.clone());

    let backdrop = use_backdrop();

    let onclose = use_memo((props.onclose.clone(), backdrop), |(onclose, backdrop)| {
        let onclose = onclose.clone();
        let backdrop = backdrop.clone();
        Callback::from(move |()| {
            if let Some(onclose) = &onclose {
                onclose.emit(());
            } else if let Some(backdrop) = &backdrop {
                backdrop.close();
            }
        })
    });

    // escape key
    {
        let disabled = props.disable_close_escape;
        let onclose = onclose.clone();
        use_event_with_window("keydown", move |e: KeyboardEvent| {
            if !disabled && e.key() == "Escape" {
                onclose.emit(());
            }
        });
    }

    // outside click

    let node_ref = use_node_ref();

    {
        let disabled = props.disable_close_click_outside;
        let onclose = onclose.clone();
        use_click_away(node_ref.clone(), move |_: Event| {
            if !disabled {
                onclose.emit(());
            }
        });
    }

    let mut class = props.variant.as_classes();
    class.push("pf-v6-c-modal-box");
    class.extend(props.class.clone());

    // same logic as PatternFly React
    let aria_labelledby = match (&props.aria_labelledby, &props.aria_label) {
        (Some(labelledby), _) => Some(labelledby.clone()),
        (None, Some(_)) => None,
        (None, None) => Some(id.clone()),
    };

    html! (
        <div
            id={id}
            {class}
            role="dialog"
            aria-modal="true"
            aria-label={props.aria_label.clone()}
            aria-labelledby={aria_labelledby}
            aria-describedby={props.aria_describedby.clone()}
            ref={node_ref}
            data-ouia-component-id={(*ouia_id).clone()}
            data-ouia-component-type={props.ouia_type}
            data-ouia-safe={props.ouia_safe}
        >
            if props.show_close {
                <div class="pf-v6-c-modal-box__close">
                    <Button
                        variant={ButtonVariant::Plain}
                        aria_label={props.close_button_aria_label.clone()}
                        onclick={onclose.reform(|_|())}
                    >
                        { Icon::Times }
                    </Button>
                </div>
            }
            { props.children.clone() }
        </div>
    )
}

/// Properties for [`ModalHeader`]
#[derive(Clone, PartialEq, Properties)]
pub struct ModalHeaderProperties {
    /// Custom content of the header, replacing the title and description.
    #[prop_or_default]
    pub children: Html,

    /// Additional classes of the header
    #[prop_or_default]
    pub class: Classes,

    /// The title of the modal
    #[prop_or_default]
    pub title: AttrValue,

    /// The ID of the title element. Can be used as `aria_labelledby` of the [`Modal`].
    #[prop_or_default]
    pub title_id: Option<AttrValue>,

    /// The description of the modal
    #[prop_or_default]
    pub description: Option<Html>,

    /// The ID of the description element. Can be used as `aria_describedby` of the [`Modal`].
    #[prop_or_default]
    pub description_id: Option<AttrValue>,
}

/// Header of a [`Modal`]
///
/// Renders either the children, or the title and the description.
#[function_component(ModalHeader)]
pub fn modal_header(props: &ModalHeaderProperties) -> Html {
    let content = if props.children != html!() {
        props.children.clone()
    } else {
        html!(
            <>
                <h1 class="pf-v6-c-modal-box__title" id={props.title_id.clone()}>
                    <span class="pf-v6-c-modal-box__title-text">{ props.title.clone() }</span>
                </h1>
                if let Some(description) = &props.description {
                    <div
                        class="pf-v6-c-modal-box__description"
                        id={props.description_id.clone()}
                    >
                        { description.clone() }
                    </div>
                }
            </>
        )
    };

    html!(
        <header class={classes!("pf-v6-c-modal-box__header", props.class.clone())}>
            { content }
        </header>
    )
}

/// Properties for [`ModalBody`]
#[derive(Clone, PartialEq, Properties)]
pub struct ModalBodyProperties {
    #[prop_or_default]
    pub children: Html,

    /// Additional classes of the body
    #[prop_or_default]
    pub class: Classes,

    #[prop_or_default]
    pub id: Option<AttrValue>,

    /// Accessible label of the body. If set, the body gets the role `region`.
    #[prop_or_default]
    pub aria_label: Option<AttrValue>,
}

/// Body of a [`Modal`]
#[function_component(ModalBody)]
pub fn modal_body(props: &ModalBodyProperties) -> Html {
    let role = props.aria_label.as_ref().map(|_| "region");

    html!(
        <div
            class={classes!("pf-v6-c-modal-box__body", props.class.clone())}
            id={props.id.clone()}
            aria-label={props.aria_label.clone()}
            {role}
        >
            { props.children.clone() }
        </div>
    )
}

/// Properties for [`ModalFooter`]
#[derive(Clone, PartialEq, Properties)]
pub struct ModalFooterProperties {
    #[prop_or_default]
    pub children: Html,

    /// Additional classes of the footer
    #[prop_or_default]
    pub class: Classes,
}

/// Footer of a [`Modal`]
#[function_component(ModalFooter)]
pub fn modal_footer(props: &ModalFooterProperties) -> Html {
    html!(
        <footer class={classes!("pf-v6-c-modal-box__footer", props.class.clone())}>
            { props.children.clone() }
        </footer>
    )
}
