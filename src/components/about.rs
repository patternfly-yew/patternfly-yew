//! About modal
use crate::prelude::{
    Button, ButtonVariant, Icon, Modal, ModalVariant, use_backdrop, use_random_id,
};
use yew::prelude::*;

/// Properties for [`About`]
#[derive(Clone, PartialEq, Properties)]
pub struct AboutModalProperties {
    /// Required Attributes
    pub brand_image_src: AttrValue,
    pub brand_image_alt: AttrValue,
    pub children: Html,

    /// Optional Attributes
    #[prop_or(AttrValue::from("About Dialog"))]
    pub aria_label: AttrValue,
    #[prop_or_default]
    pub background_image_src: AttrValue,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or(AttrValue::from("Close dialog"))]
    pub close_button_aria_label: AttrValue,
    #[prop_or_default]
    pub product_name: AttrValue,
    #[prop_or_default]
    pub trademark: AttrValue,
    #[prop_or_default]
    pub onclose: Option<Callback<()>>,
    /// Don't wrap the children in a content container (`pf-v6-c-content`)
    ///
    /// The content container styles plain HTML elements. This also applies to elements
    /// rendered by components, e.g. a horizontal [`crate::prelude::DescriptionList`] will be
    /// broken by the styles for `dl`. Set this to `true` in such cases.
    #[prop_or_default]
    pub has_no_content_container: bool,

    /// Additional attributes not included in PF React
    /// Disable closing the modal when the escape key is pressed
    #[prop_or_default]
    pub disable_close_escape: bool,
    /// Disable closing the modal when the user clicks outside the modal
    #[prop_or_default]
    pub disable_close_click_outside: bool,
    /// Id of the outermost element
    #[prop_or_default]
    pub id: Option<AttrValue>,
}

/// About modal component
///
/// > An **about modal** displays information about an application like product version number(s), as well as any appropriate legal text.
///
/// See: <https://www.patternfly.org/components/about-modal>
///
/// The about modal is rendered inside a large [`Modal`], the same way PatternFly React does.
/// Like the [`Modal`], it should be centered using a [`crate::prelude::Bullseye`] with
/// `plain=true`.
///
/// Unless `has_no_content_container` is set, the children are wrapped in a content container
/// (`pf-v6-c-content`), styling plain HTML elements.
///
/// For a complete example, see the PatternFly Yew quickstart.
///
/// ## Properties
///
/// Defined by [`AboutModalProperties`].
///
/// ## Contexts
///
/// If the modal dialog is wrapped by a [`crate::prelude::BackdropViewer`] component and no
/// `onclose` callback is set, then it will automatically close the backdrop when the modal dialog
/// gets closed.
///
#[function_component(AboutModal)]
pub fn about_modal(props: &AboutModalProperties) -> Html {
    let backdrop = use_backdrop();

    let onclose = use_memo(
        (props.onclose.clone(), backdrop.clone()),
        |(onclose, backdrop)| {
            let onclose = onclose.clone();
            let backdrop = backdrop.clone();
            Callback::from(move |()| {
                if let Some(onclose) = &onclose {
                    onclose.emit(());
                } else if let Some(backdrop) = &backdrop {
                    backdrop.close();
                }
            })
        },
    );

    let style = if props.background_image_src.is_empty() {
        None
    } else {
        Some(format!(
            "--pf-v6-c-about-modal-box--BackgroundImage: url({});",
            props.background_image_src
        ))
    };

    let header_id = use_random_id();

    let (aria_labelledby, aria_label, header) = if props.product_name.is_empty() {
        // if we don't have a product name, use the aria label
        (None, Some(props.aria_label.clone()), html!())
    } else {
        // if we have a product name, use it for the header, set the header id and ignore the label
        (
            Some(AttrValue::from((*header_id).to_string())),
            None,
            html!(
                <div class="pf-v6-c-about-modal-box__header">
                    <h1 class="pf-v6-c-title pf-m-4xl" id={*header_id}>
                        { props.product_name.clone() }
                    </h1>
                </div>
            ),
        )
    };

    let body = if props.has_no_content_container {
        props.children.clone()
    } else {
        html!(<div class="pf-v6-c-content">{ props.children.clone() }</div>)
    };

    html!(
        <Modal
            variant={ModalVariant::Large}
            show_close=false
            id={props.id.clone()}
            {aria_label}
            {aria_labelledby}
            onclose={props.onclose.clone()}
            disable_close_escape={props.disable_close_escape}
            disable_close_click_outside={props.disable_close_click_outside}
        >
            <div
                class={classes!("pf-v6-c-about-modal-box", props.class.clone())}
                {style}
            >
                if !props.brand_image_src.is_empty() {
                    <div class="pf-v6-c-about-modal-box__brand">
                        <img
                            class="pf-v6-c-about-modal-box__brand-image"
                            src={props.brand_image_src.clone()}
                            alt={props.brand_image_alt.clone()}
                        />
                    </div>
                }
                <div class="pf-v6-c-about-modal-box__close">
                    <Button
                        variant={ButtonVariant::Plain}
                        aria_label={props.close_button_aria_label.clone()}
                        onclick={onclose.reform(|_|())}
                    >
                        { Icon::Times }
                    </Button>
                </div>
                { header }
                <div class="pf-v6-c-about-modal-box__content">
                    <div class="pf-v6-c-about-modal-box__body">{ body }</div>
                    if !props.trademark.is_empty() {
                        <p class="pf-v6-c-about-modal-box__strapline">{ props.trademark.clone() }</p>
                    }
                </div>
            </div>
        </Modal>
    )
}
