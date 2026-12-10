use crate::error::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    List,
    Get,
    Update,
    UpdateMany,
    Create,
    Delete,
}

impl Op {
    pub fn name(self) -> &'static str {
        match self {
            Op::List => "list",
            Op::Get => "get",
            Op::Update => "update",
            Op::UpdateMany => "update-many",
            Op::Create => "create",
            Op::Delete => "delete",
        }
    }

    pub fn takes_key(self) -> bool {
        matches!(self, Op::Get | Op::Update | Op::Delete)
    }

    pub fn is_write(self) -> bool {
        matches!(self, Op::Update | Op::UpdateMany | Op::Create | Op::Delete)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKey {
    /// `id`. Besides numbers, it can be an order status name or a webhook UUID.
    Id,
    ProductNo,
    None,
}

impl ItemKey {
    pub fn field(self) -> Option<&'static str> {
        match self {
            ItemKey::Id => Some("id"),
            ItemKey::ProductNo => Some("product_no"),
            ItemKey::None => None,
        }
    }
}

#[derive(Debug)]
pub struct Resource {
    pub name: &'static str,
    pub label: &'static str,
    pub key: ItemKey,
    pub ops: &'static [Op],
}

const LIST_GET: &[Op] = &[Op::List, Op::Get];
const NO_CREATE: &[Op] = &[Op::List, Op::Get, Op::Update, Op::UpdateMany];
const NO_DELETE: &[Op] = &[Op::List, Op::Get, Op::Update, Op::UpdateMany, Op::Create];

pub static RESOURCES: &[Resource] = &[
    Resource {
        name: "bookmarks",
        label: "お気に入り",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "categories",
        label: "商品カテゴリ",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "customer_customs",
        label: "会員カスタム項目",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "customers",
        label: "会員",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "estimate_products",
        label: "見積商品",
        key: ItemKey::Id,
        ops: LIST_GET,
    },
    Resource {
        name: "estimates",
        label: "見積",
        key: ItemKey::Id,
        ops: LIST_GET,
    },
    Resource {
        name: "logistics",
        label: "出荷",
        key: ItemKey::Id,
        ops: NO_CREATE,
    },
    Resource {
        name: "order_customs",
        label: "受注カスタム項目",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "order_products",
        label: "受注商品",
        key: ItemKey::Id,
        ops: NO_CREATE,
    },
    Resource {
        name: "order_statuses",
        label: "受注ステータス",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "orders",
        label: "受注",
        key: ItemKey::Id,
        ops: NO_CREATE,
    },
    Resource {
        name: "other_addresses",
        label: "会員別配送先",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "points",
        label: "ポイント",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "price_groups",
        label: "価格グループ",
        key: ItemKey::Id,
        ops: LIST_GET,
    },
    Resource {
        name: "product_customs",
        label: "商品基本カスタム項目",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "product_features",
        label: "商品特集",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "product_set_customs",
        label: "商品セットカスタム項目",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "product_set_options",
        label: "商品オプション",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "product_sets",
        label: "商品セット",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "product_stock",
        label: "在庫",
        key: ItemKey::ProductNo,
        ops: NO_CREATE,
    },
    Resource {
        name: "products",
        label: "商品基本",
        key: ItemKey::Id,
        ops: NO_DELETE,
    },
    Resource {
        name: "script_tags",
        label: "スクリプトタグ",
        key: ItemKey::Id,
        ops: &[
            Op::List,
            Op::Get,
            Op::Update,
            Op::UpdateMany,
            Op::Create,
            Op::Delete,
        ],
    },
    Resource {
        name: "shipping_groups",
        label: "配送グループ",
        key: ItemKey::Id,
        ops: LIST_GET,
    },
    Resource {
        name: "user",
        label: "アカウント情報",
        key: ItemKey::None,
        ops: LIST_GET,
    },
    Resource {
        name: "view_groups",
        label: "表示グループ",
        key: ItemKey::Id,
        ops: LIST_GET,
    },
    Resource {
        name: "webhooks",
        label: "Webhook",
        key: ItemKey::Id,
        ops: &[Op::List, Op::Get, Op::Update, Op::Create, Op::Delete],
    },
];

pub fn find(name: &str) -> Result<&'static Resource, Error> {
    RESOURCES.iter().find(|r| r.name == name).ok_or_else(|| {
        Error::Usage(format!(
            "{name} というリソースはありません。kago resources で一覧を表示できます。"
        ))
    })
}

impl Resource {
    pub fn read_scope(&self) -> String {
        self.scope("read")
    }

    pub fn write_scope(&self) -> Option<String> {
        self.ops
            .iter()
            .any(|op| op.is_write())
            .then(|| self.scope("write"))
    }

    /// Scopes are named `<resource>-read` and `<resource>-write`.
    /// The scope list in the API documentation leaves out order_statuses.
    fn scope(&self, access: &str) -> String {
        if self.name == "order_statuses" {
            return "unknown".to_string();
        }
        format!("{}-{access}", self.name)
    }

    pub fn require(&self, op: Op) -> Result<(), Error> {
        if self.ops.contains(&op) {
            return Ok(());
        }
        let supported: Vec<&str> = self.ops.iter().map(|o| o.name()).collect();
        Err(Error::Usage(format!(
            "{} では {} を使えません。使える操作: {}",
            self.name,
            op.name(),
            supported.join(", ")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource(name: &str) -> &'static Resource {
        find(name).unwrap_or_else(|_| panic!("{name} is not in the table"))
    }

    #[test]
    fn lists_every_resource_in_api_v1() {
        let names: Vec<&str> = RESOURCES.iter().map(|r| r.name).collect();
        assert_eq!(
            names,
            [
                "bookmarks",
                "categories",
                "customer_customs",
                "customers",
                "estimate_products",
                "estimates",
                "logistics",
                "order_customs",
                "order_products",
                "order_statuses",
                "orders",
                "other_addresses",
                "points",
                "price_groups",
                "product_customs",
                "product_features",
                "product_set_customs",
                "product_set_options",
                "product_sets",
                "product_stock",
                "products",
                "script_tags",
                "shipping_groups",
                "user",
                "view_groups",
                "webhooks",
            ]
        );
    }

    #[test]
    fn product_stock_is_keyed_by_product_no_and_cannot_be_created() {
        let r = resource("product_stock");
        assert_eq!(r.key, ItemKey::ProductNo);
        assert_eq!(r.ops, [Op::List, Op::Get, Op::Update, Op::UpdateMany]);
        assert_eq!(r.read_scope(), "product_stock-read");
        assert_eq!(r.write_scope().as_deref(), Some("product_stock-write"));
    }

    #[test]
    fn products_support_every_op_but_delete() {
        let r = resource("products");
        assert_eq!(r.key, ItemKey::Id);
        assert_eq!(
            r.ops,
            [Op::List, Op::Get, Op::Update, Op::UpdateMany, Op::Create]
        );
        assert_eq!(r.write_scope().as_deref(), Some("products-write"));
    }

    #[test]
    fn script_tags_and_webhooks_can_be_deleted() {
        assert_eq!(
            resource("script_tags").ops,
            [
                Op::List,
                Op::Get,
                Op::Update,
                Op::UpdateMany,
                Op::Create,
                Op::Delete
            ]
        );
        assert_eq!(
            resource("webhooks").ops,
            [Op::List, Op::Get, Op::Update, Op::Create, Op::Delete]
        );
    }

    #[test]
    fn estimates_are_read_only_without_a_write_scope() {
        let r = resource("estimates");
        assert_eq!(r.ops, [Op::List, Op::Get]);
        assert_eq!(r.read_scope(), "estimates-read");
        assert_eq!(r.write_scope(), None);
    }

    #[test]
    fn order_statuses_have_no_documented_scope() {
        let r = resource("order_statuses");
        assert_eq!(r.key, ItemKey::Id);
        assert_eq!(r.read_scope(), "unknown");
        assert_eq!(r.write_scope().as_deref(), Some("unknown"));
    }

    #[test]
    fn user_takes_no_key() {
        let r = resource("user");
        assert_eq!(r.key, ItemKey::None);
        assert_eq!(r.ops, [Op::List, Op::Get]);
        assert_eq!(r.read_scope(), "user-read");
        assert_eq!(r.write_scope(), None);
    }
}
