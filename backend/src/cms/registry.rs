use super::{object, string};
use laravel::broadcast::__serde_json::Value;

#[derive(Clone, Debug)]
pub struct FieldDefinition {
    pub key: String,
    pub label: String,
    pub kind: String,
    pub required: bool,
}

#[derive(Clone, Debug)]
pub struct SectionDefinition {
    pub key: String,
    pub section_type: String,
    pub label: String,
    pub fields: Vec<FieldDefinition>,
    pub item_fields: Vec<FieldDefinition>,
}

#[derive(Clone, Debug)]
pub struct TemplateDefinition {
    pub template_id: String,
    pub name: String,
    pub slug: String,
    pub schema_version: i64,
    pub sections: Vec<SectionDefinition>,
}

#[derive(Clone, Debug)]
pub struct RepeaterDefinition {
    pub group: String,
    pub label: String,
    pub fields: Vec<FieldDefinition>,
}

#[derive(Clone, Debug)]
pub struct GlobalDefinition {
    pub key: String,
    pub name: String,
    pub fields: Vec<FieldDefinition>,
    pub repeaters: Vec<RepeaterDefinition>,
}

fn field(key: &str, label: &str, kind: &str, required: bool) -> FieldDefinition {
    FieldDefinition {
        key: key.to_owned(),
        label: label.to_owned(),
        kind: kind.to_owned(),
        required,
    }
}

fn section(
    key: &str,
    section_type: &str,
    label: &str,
    fields: Vec<FieldDefinition>,
    item_fields: Vec<FieldDefinition>,
) -> SectionDefinition {
    SectionDefinition {
        key: key.to_owned(),
        section_type: section_type.to_owned(),
        label: label.to_owned(),
        fields,
        item_fields,
    }
}

fn text_fields(fields: &[(&str, &str, bool)]) -> Vec<FieldDefinition> {
    fields
        .iter()
        .map(|(key, label, required)| field(key, label, "text", *required))
        .collect()
}

fn homepage_template() -> TemplateDefinition {
    TemplateDefinition {
        template_id: "home".to_owned(),
        name: "Homepage".to_owned(),
        slug: "/".to_owned(),
        schema_version: 1,
        sections: vec![
            section(
                "hero",
                "hero",
                "Hero",
                vec![
                    field("eyebrow", "Eyebrow", "text", false),
                    field("heading", "Heading", "text", true),
                    field("description", "Description", "textarea", true),
                    field("location", "Location", "text", false),
                    field("live_feed", "Live feed label", "text", false),
                    field("background_image", "Background image", "image", true),
                    field("image_alt", "Background image alt text", "text", true),
                    field("primary_label", "Primary button label", "text", false),
                    field("primary_url", "Primary button URL", "url", false),
                    field("secondary_label", "Secondary button label", "text", false),
                    field("secondary_url", "Secondary button URL", "url", false),
                    field("product_label", "On-screen product label", "text", false),
                    field("product_price", "On-screen price", "text", false),
                    field("product_url", "On-screen product URL", "url", false),
                    field(
                        "search_placeholder",
                        "Quick search placeholder",
                        "text",
                        false,
                    ),
                    field("search_url", "Quick search URL", "url", false),
                    field(
                        "search_param",
                        "Quick search query parameter",
                        "text",
                        false,
                    ),
                ],
                vec![],
            ),
            section(
                "quick_actions",
                "quick_actions",
                "Quick actions",
                vec![field("heading", "Heading (optional)", "text", false)],
                text_fields(&[
                    ("label", "Label", true),
                    ("description", "Description", false),
                    ("url", "URL", true),
                    ("accent", "Accent (yellow or red)", false),
                ]),
            ),
            section(
                "inventory_preview",
                "inventory_preview",
                "Inventory preview",
                vec![
                    field("eyebrow", "Eyebrow", "text", false),
                    field("heading", "Heading", "text", true),
                    field("description", "Description", "textarea", false),
                    field("limit", "Product limit (0 = all)", "number", true),
                    field("featured_slug", "Featured product slug", "text", false),
                ],
                vec![],
            ),
            section(
                "categories",
                "categories",
                "Categories",
                vec![
                    field("eyebrow", "Eyebrow", "text", false),
                    field("heading", "Heading", "text", true),
                    field("description", "Description", "textarea", false),
                ],
                vec![],
            ),
            section(
                "fresh_arrivals",
                "fresh_arrivals",
                "Fresh arrivals",
                vec![
                    field("eyebrow", "Eyebrow", "text", false),
                    field("heading", "Heading", "text", true),
                    field("featured_slug", "Featured product slug", "text", true),
                    field("featured_label", "Featured badge", "text", false),
                    field("featured_background", "Featured background", "image", false),
                    field("featured_button", "Featured button label", "text", false),
                ],
                text_fields(&[("slug", "Product slug", true)]),
            ),
            section(
                "services",
                "services",
                "Sell and delivery services",
                vec![
                    field("sell_heading", "Sell heading", "text", true),
                    field("sell_description", "Sell description", "textarea", false),
                    field("delivery_heading", "Delivery heading", "text", true),
                    field(
                        "delivery_description",
                        "Delivery description",
                        "textarea",
                        false,
                    ),
                    field("sell_url", "Sell link", "url", false),
                    field("delivery_url", "Delivery link", "url", false),
                ],
                text_fields(&[("number", "Step number", true), ("text", "Step text", true)]),
            ),
            section(
                "photos",
                "photos",
                "News and photo cards",
                vec![
                    field("eyebrow", "Eyebrow", "text", false),
                    field("heading", "Heading", "text", true),
                ],
                vec![
                    field("image", "Image", "image", true),
                    field("alt", "Image alt text", "text", true),
                    field("eyebrow", "Eyebrow", "text", false),
                    field("title", "Title", "text", true),
                    field("url", "Link", "url", false),
                ],
            ),
        ],
    }
}

fn inventory_template() -> TemplateDefinition {
    TemplateDefinition {
        template_id: "inventory".to_owned(),
        name: "Inventory".to_owned(),
        slug: "/inventory".to_owned(),
        schema_version: 1,
        sections: vec![
            section(
                "inventory_header",
                "inventory_header",
                "Inventory heading",
                vec![
                    field("eyebrow", "Eyebrow", "text", false),
                    field("heading", "Heading", "text", true),
                    field("description", "Description", "textarea", false),
                ],
                vec![],
            ),
            section(
                "catalog_controls",
                "catalog_controls",
                "Catalog controls",
                vec![
                    field("default_sort", "Default sort", "text", true),
                    field("reset_url", "Reset URL", "url", false),
                    field("show_filters", "Show filters", "boolean", true),
                ],
                vec![],
            ),
            section(
                "product_results",
                "product_results",
                "Product results",
                vec![
                    field("heading", "Results heading (optional)", "text", false),
                    field("empty_heading", "Empty state heading", "text", true),
                    field(
                        "empty_description",
                        "Empty state description",
                        "textarea",
                        true,
                    ),
                ],
                vec![],
            ),
        ],
    }
}

fn product_detail_template() -> TemplateDefinition {
    TemplateDefinition {
        template_id: "product_detail".to_owned(),
        name: "Product details".to_owned(),
        slug: "/products/{slug}".to_owned(),
        schema_version: 1,
        sections: vec![
            section(
                "product_summary",
                "product_summary",
                "Product summary and order request",
                vec![
                    field("eyebrow", "Eyebrow (optional)", "text", false),
                    field("empty_image_text", "Empty image message", "text", true),
                    field("order_title", "Order form title", "text", true),
                    field("order_intro", "Order form introduction", "textarea", true),
                    field("order_button_label", "Order button label", "text", true),
                    field(
                        "order_success_message",
                        "Order success message",
                        "text",
                        true,
                    ),
                ],
                vec![],
            ),
            section(
                "product_information",
                "product_information",
                "Description and specifications",
                vec![
                    field("description_heading", "Description heading", "text", true),
                    field(
                        "description_fallback",
                        "Description fallback",
                        "textarea",
                        false,
                    ),
                ],
                vec![],
            ),
        ],
    }
}

pub fn templates() -> Vec<TemplateDefinition> {
    vec![
        homepage_template(),
        inventory_template(),
        product_detail_template(),
    ]
}

pub fn template(template_id: &str) -> Option<TemplateDefinition> {
    templates()
        .into_iter()
        .find(|item| item.template_id == template_id)
}

pub fn section_definition(template_id: &str, section_type: &str) -> Option<SectionDefinition> {
    template(template_id)?
        .sections
        .into_iter()
        .find(|item| item.section_type == section_type)
}

pub fn template_schema(template: &TemplateDefinition) -> Value {
    let sections = template
        .sections
        .iter()
        .map(|section| {
            object(vec![
                ("key", string(&section.key)),
                ("type", string(&section.section_type)),
                ("label", string(&section.label)),
                ("fields", fields_schema(&section.fields)),
                ("itemFields", fields_schema(&section.item_fields)),
            ])
        })
        .collect();
    object(vec![
        ("templateId", string(&template.template_id)),
        ("name", string(&template.name)),
        ("slug", string(&template.slug)),
        ("schemaVersion", Value::from(template.schema_version)),
        ("sections", Value::Array(sections)),
    ])
}

pub fn fields_schema(fields: &[FieldDefinition]) -> Value {
    Value::Array(
        fields
            .iter()
            .map(|field| {
                object(vec![
                    ("key", string(&field.key)),
                    ("label", string(&field.label)),
                    ("kind", string(&field.kind)),
                    ("required", Value::from(field.required)),
                ])
            })
            .collect(),
    )
}

pub fn initial_sections(template_id: &str) -> Vec<(String, String, i64, bool, Value)> {
    match template_id {
        "home" => vec![
            (
                "hero".to_owned(),
                "hero".to_owned(),
                0,
                true,
                object(vec![
                    (
                        "eyebrow",
                        string("Burlington, NC · 170,000 sq. ft. warehouse"),
                    ),
                    ("heading", string("NEW AND USED COMMERCIAL GYM EQUIPMENT.")),
                    (
                        "description",
                        string(
                            "Name-brand new, demo, and pre-owned commercial equipment. If you see it in the video, it's sitting in our Burlington warehouse right now",
                        ),
                    ),
                    (
                        "location",
                        string("Burlington, NC · 170,000 sq. ft. warehouse"),
                    ),
                    (
                        "live_feed",
                        string("LIVE VIDEO FEED · 170,000 SQ. FT. SHOWROOM"),
                    ),
                    ("background_image", string("/images/hero-warehouse.webp")),
                    ("image_alt", string("Super Fitness warehouse gym equipment")),
                    ("primary_label", string("BROWSE STOCK →")),
                    ("primary_url", string("/inventory")),
                    ("secondary_label", string("SELL YOUR EQUIPMENT →")),
                    ("secondary_url", string("/#sell")),
                    ("product_label", string("Rubber dumbbells, 5 to 100 lb")),
                    ("product_price", string("$3,999")),
                    ("product_url", string("/inventory?q=rubber")),
                    ("search_placeholder", string("Quick search equipment")),
                    ("search_url", string("/inventory")),
                    ("search_param", string("q")),
                ]),
            ),
            (
                "quick_actions".to_owned(),
                "quick_actions".to_owned(),
                1,
                true,
                object(vec![
                    ("heading", string("")),
                    (
                        "items",
                        Value::Array(vec![
                            action(
                                "SHOP EQUIPMENT",
                                "{count} listings on the floor",
                                "/inventory",
                                "yellow",
                            ),
                            action(
                                "SHIPPING QUOTE",
                                "Delivered anywhere in the US",
                                "/#delivery",
                                "red",
                            ),
                            action(
                                "SELL EQUIPMENT",
                                "We buy used gym equipment",
                                "/#sell",
                                "yellow",
                            ),
                            action(
                                "CONTACT US",
                                "Bryce · Steven · Mon-Fri 9-5",
                                "/#contact",
                                "red",
                            ),
                        ]),
                    ),
                ]),
            ),
            (
                "inventory_preview".to_owned(),
                "inventory_preview".to_owned(),
                2,
                true,
                object(vec![
                    ("eyebrow", string("Shop the floor")),
                    ("heading", string("Equipment ready for your next session.")),
                    (
                        "description",
                        string("Browse the latest new, demo, used, and clearance equipment."),
                    ),
                    ("limit", Value::from(0)),
                    ("featured_slug", string("life-fitness-signature-circuit")),
                ]),
            ),
            (
                "categories".to_owned(),
                "categories".to_owned(),
                3,
                true,
                object(vec![
                    (
                        "eyebrow",
                        string("Stock by type / Counted from the live list"),
                    ),
                    ("heading", string("Gym equipment categories")),
                    ("description", string("")),
                ]),
            ),
            (
                "fresh_arrivals".to_owned(),
                "fresh_arrivals".to_owned(),
                4,
                true,
                object(vec![
                    ("eyebrow", string("New arrivals")),
                    ("heading", string("Fresh off the truck")),
                    ("featured_slug", string("life-fitness-signature-circuit")),
                    ("featured_label", string("Full gym package / whole circuit")),
                    ("featured_background", string("/images/hero-gym.webp")),
                    ("featured_button", string("View full circuit")),
                    (
                        "items",
                        Value::Array(vec![
                            item(&[("slug", string("stairmaster-4g"))]),
                            item(&[("slug", string("hammer-strength-super-squat-press"))]),
                            item(&[("slug", string("freemotion-i109b-incline-trainer"))]),
                            item(&[("slug", string("life-fitness-insignia-leg-press"))]),
                        ]),
                    ),
                ]),
            ),
            (
                "services".to_owned(),
                "services".to_owned(),
                5,
                true,
                object(vec![
                    ("sell_heading", string("Yes! We buy used gym equipment.")),
                    (
                        "sell_description",
                        string("Tell us what you have and send a few photos."),
                    ),
                    ("delivery_heading", string("We deliver to your door.")),
                    (
                        "delivery_description",
                        string(
                            "Get the delivery price before you buy. Home or commercial, anywhere in the US.",
                        ),
                    ),
                    ("sell_url", string("/#sell")),
                    ("delivery_url", string("/#delivery")),
                    (
                        "items",
                        Value::Array(vec![
                            item(&[
                                ("number", string("01")),
                                (
                                    "text",
                                    string("Tell us what you have and send a few photos"),
                                ),
                            ]),
                            item(&[
                                ("number", string("02")),
                                ("text", string("We look at brand, age and condition")),
                            ]),
                            item(&[
                                ("number", string("03")),
                                (
                                    "text",
                                    string("You get a number. We collect, or you deliver"),
                                ),
                            ]),
                        ]),
                    ),
                ]),
            ),
            (
                "photos".to_owned(),
                "photos".to_owned(),
                6,
                true,
                object(vec![
                    ("eyebrow", string("Latest news & blogs")),
                    ("heading", string("Where our equipment ended up.")),
                    (
                        "items",
                        Value::Array(vec![
                            photo(
                                "/images/photos/fit-club-vegas.webp",
                                "Inside Fit Club Vegas-Henderson retro powerhouse",
                                "Inside Fit Club Vegas-Henderson: Ryan Diaz’s 10,000 sq. ft. retro powerhouse",
                            ),
                            photo(
                                "/images/photos/alphaland.webp",
                                "Christian Guzman upgrades Alphaland gym equipment",
                                "Behind the scenes: Christian Guzman upgrades Alphaland",
                            ),
                            photo(
                                "/images/photos/muscle-beach.webp",
                                "Touring Muscle Beach Miami gym equipment event",
                                "Touring Muscle Beach Miami",
                            ),
                        ]),
                    ),
                ]),
            ),
        ],
        "inventory" => vec![
            (
                "inventory_header".to_owned(),
                "inventory_header".to_owned(),
                0,
                true,
                object(vec![
                    (
                        "eyebrow",
                        string("Stock list / {count} listings / Updated daily"),
                    ),
                    ("heading", string("Everything on the Floor.")),
                    ("description", string("")),
                ]),
            ),
            (
                "catalog_controls".to_owned(),
                "catalog_controls".to_owned(),
                1,
                true,
                object(vec![
                    ("default_sort", string("price_desc")),
                    ("reset_url", string("/inventory?sort=price_desc")),
                    ("show_filters", Value::from(true)),
                ]),
            ),
            (
                "product_results".to_owned(),
                "product_results".to_owned(),
                2,
                true,
                object(vec![
                    ("heading", string("")),
                    (
                        "empty_heading",
                        string("No equipment matches these filters."),
                    ),
                    (
                        "empty_description",
                        string("Try removing a filter or searching for another brand or machine."),
                    ),
                ]),
            ),
        ],
        "product_detail" => vec![
            (
                "product_summary".to_owned(),
                "product_summary".to_owned(),
                0,
                true,
                object(vec![
                    ("eyebrow", string("")),
                    (
                        "empty_image_text",
                        string("No image is available for this product."),
                    ),
                    ("order_title", string("Request this product")),
                    (
                        "order_intro",
                        string(
                            "Send your details and our team will contact you to confirm the order.",
                        ),
                    ),
                    ("order_button_label", string("Order Now")),
                    (
                        "order_success_message",
                        string("Thank you — your order request has been received."),
                    ),
                ]),
            ),
            (
                "product_information".to_owned(),
                "product_information".to_owned(),
                1,
                true,
                object(vec![
                    ("description_heading", string("Description")),
                    (
                        "description_fallback",
                        string("Contact Super Fitness for more information about this product."),
                    ),
                ]),
            ),
        ],
        _ => Vec::new(),
    }
}

fn action(label: &str, description: &str, url: &str, accent: &str) -> Value {
    item(&[
        ("label", string(label)),
        ("description", string(description)),
        ("url", string(url)),
        ("accent", string(accent)),
    ])
}

fn photo(image: &str, alt: &str, title: &str) -> Value {
    item(&[
        ("image", string(image)),
        ("alt", string(alt)),
        ("eyebrow", string("Gym tour")),
        ("title", string(title)),
        ("url", string("")),
    ])
}

fn item(entries: &[(&str, Value)]) -> Value {
    object(
        entries
            .iter()
            .map(|(key, value)| (*key, value.clone()))
            .collect(),
    )
}

pub fn global_definitions() -> Vec<GlobalDefinition> {
    vec![
        GlobalDefinition {
            key: "header".to_owned(),
            name: "Global Header".to_owned(),
            fields: vec![
                field("logo_src", "Logo image", "image", true),
                field("logo_alt", "Logo alt text", "text", true),
                field("logo_href", "Logo URL", "url", true),
                field("logo_visible", "Show logo", "boolean", true),
                field("search_visible", "Show search", "boolean", true),
                field("search_placeholder", "Search placeholder", "text", false),
                field("search_url", "Search URL", "url", false),
                field("search_param", "Search query parameter", "text", false),
                field("cta_label", "CTA label", "text", false),
                field("cta_url", "CTA URL", "url", false),
                field("cta_visible", "Show CTA", "boolean", true),
                field(
                    "social_visible",
                    "Show social preview links",
                    "boolean",
                    true,
                ),
            ],
            repeaters: vec![
                RepeaterDefinition {
                    group: "navigation".to_owned(),
                    label: "Main navigation".to_owned(),
                    fields: vec![
                        field("label", "Label", "text", true),
                        field("url", "URL", "url", false),
                        field("visible", "Visible (true or false)", "boolean", true),
                    ],
                },
                RepeaterDefinition {
                    group: "navigation_dropdowns".to_owned(),
                    label: "Dropdown links".to_owned(),
                    fields: vec![
                        field("parent", "Parent navigation label", "text", true),
                        field("label", "Dropdown link label", "text", true),
                        field("url", "URL", "url", true),
                        field("visible", "Visible (true or false)", "boolean", true),
                    ],
                },
                RepeaterDefinition {
                    group: "social_links".to_owned(),
                    label: "Social media preview links".to_owned(),
                    fields: text_fields(&[("label", "Label", true), ("url", "URL", true)]),
                },
            ],
        },
        GlobalDefinition {
            key: "footer".to_owned(),
            name: "Global Footer".to_owned(),
            fields: vec![
                field("logo_src", "Logo image", "image", true),
                field("logo_alt", "Logo alt text", "text", true),
                field("logo_href", "Logo URL", "url", true),
                field("description", "Footer description", "textarea", false),
                field("contact_phone", "Phone", "text", false),
                field("contact_address", "Address", "textarea", false),
                field("contact_hours", "Opening hours", "textarea", false),
                field("copyright", "Copyright text", "text", false),
                field("privacy_policy_url", "Privacy policy URL", "url", false),
                field("terms_url", "Terms and conditions URL", "url", false),
                field("show_contact", "Show contact information", "boolean", true),
                field("show_navigation", "Show navigation", "boolean", true),
                field("show_social", "Show social links", "boolean", true),
            ],
            repeaters: vec![
                RepeaterDefinition {
                    group: "navigation_links".to_owned(),
                    label: "Navigation columns and links".to_owned(),
                    fields: text_fields(&[
                        ("column", "Column heading", true),
                        ("label", "Link label", true),
                        ("url", "URL", false),
                    ]),
                },
                RepeaterDefinition {
                    group: "social_links".to_owned(),
                    label: "Social media links".to_owned(),
                    fields: text_fields(&[("label", "Label", true), ("url", "URL", true)]),
                },
                RepeaterDefinition {
                    group: "legal_links".to_owned(),
                    label: "Legal links".to_owned(),
                    fields: text_fields(&[("label", "Label", true), ("url", "URL", true)]),
                },
            ],
        },
    ]
}

pub fn global_definition(key: &str) -> Option<GlobalDefinition> {
    global_definitions()
        .into_iter()
        .find(|definition| definition.key == key)
}
