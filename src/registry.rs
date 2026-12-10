//! The B-Cart API V1 resources and the operations each one supports.
//! Every decision about whether an operation is allowed comes from this table.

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

    /// Whether the operation addresses one record by key.
    pub fn takes_key(self) -> bool {
        matches!(self, Op::Get | Op::Update | Op::Delete)
    }

    pub fn is_write(self) -> bool {
        matches!(self, Op::Update | Op::UpdateMany | Op::Create | Op::Delete)
    }
}

/// The field that goes in the URL to address one record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKey {
    /// `id`. Besides numbers, it can be an order status name or a webhook UUID.
    Id,
    /// `product_no` (the product number).
    ProductNo,
    /// Takes no key (`user`).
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

/// A scope listed in the scope list of the API documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Named(&'static str),
    /// Not in the scope list.
    Undocumented,
}

impl Scope {
    pub fn as_str(self) -> &'static str {
        match self {
            Scope::Named(name) => name,
            Scope::Undocumented => "unknown",
        }
    }
}

#[derive(Debug)]
pub struct Resource {
    pub name: &'static str,
    pub label: &'static str,
    pub key: ItemKey,
    pub read_scope: Scope,
    pub write_scope: Option<Scope>,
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
        read_scope: Scope::Named("bookmarks-read"),
        write_scope: Some(Scope::Named("bookmarks-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "categories",
        label: "商品カテゴリ",
        key: ItemKey::Id,
        read_scope: Scope::Named("categories-read"),
        write_scope: Some(Scope::Named("categories-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "customer_customs",
        label: "会員カスタム項目",
        key: ItemKey::Id,
        read_scope: Scope::Named("customer_customs-read"),
        write_scope: Some(Scope::Named("customer_customs-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "customers",
        label: "会員",
        key: ItemKey::Id,
        read_scope: Scope::Named("customers-read"),
        write_scope: Some(Scope::Named("customers-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "estimate_products",
        label: "見積商品",
        key: ItemKey::Id,
        read_scope: Scope::Named("estimate_products-read"),
        write_scope: None,
        ops: LIST_GET,
    },
    Resource {
        name: "estimates",
        label: "見積",
        key: ItemKey::Id,
        read_scope: Scope::Named("estimates-read"),
        write_scope: None,
        ops: LIST_GET,
    },
    Resource {
        name: "logistics",
        label: "出荷",
        key: ItemKey::Id,
        read_scope: Scope::Named("logistics-read"),
        write_scope: Some(Scope::Named("logistics-write")),
        ops: NO_CREATE,
    },
    Resource {
        name: "order_customs",
        label: "受注カスタム項目",
        key: ItemKey::Id,
        read_scope: Scope::Named("order_customs-read"),
        write_scope: Some(Scope::Named("order_customs-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "order_products",
        label: "受注商品",
        key: ItemKey::Id,
        read_scope: Scope::Named("order_products-read"),
        write_scope: Some(Scope::Named("order_products-write")),
        ops: NO_CREATE,
    },
    Resource {
        name: "order_statuses",
        label: "受注ステータス",
        key: ItemKey::Id,
        read_scope: Scope::Undocumented,
        write_scope: Some(Scope::Undocumented),
        ops: NO_DELETE,
    },
    Resource {
        name: "orders",
        label: "受注",
        key: ItemKey::Id,
        read_scope: Scope::Named("orders-read"),
        write_scope: Some(Scope::Named("orders-write")),
        ops: NO_CREATE,
    },
    Resource {
        name: "other_addresses",
        label: "会員別配送先",
        key: ItemKey::Id,
        read_scope: Scope::Named("other_addresses-read"),
        write_scope: Some(Scope::Named("other_addresses-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "points",
        label: "ポイント",
        key: ItemKey::Id,
        read_scope: Scope::Named("points-read"),
        write_scope: Some(Scope::Named("points-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "price_groups",
        label: "価格グループ",
        key: ItemKey::Id,
        read_scope: Scope::Named("price_groups-read"),
        write_scope: None,
        ops: LIST_GET,
    },
    Resource {
        name: "product_customs",
        label: "商品基本カスタム項目",
        key: ItemKey::Id,
        read_scope: Scope::Named("product_customs-read"),
        write_scope: Some(Scope::Named("product_customs-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "product_features",
        label: "商品特集",
        key: ItemKey::Id,
        read_scope: Scope::Named("product_features-read"),
        write_scope: Some(Scope::Named("product_features-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "product_set_customs",
        label: "商品セットカスタム項目",
        key: ItemKey::Id,
        read_scope: Scope::Named("product_set_customs-read"),
        write_scope: Some(Scope::Named("product_set_customs-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "product_set_options",
        label: "商品オプション",
        key: ItemKey::Id,
        read_scope: Scope::Named("product_set_options-read"),
        write_scope: Some(Scope::Named("product_set_options-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "product_sets",
        label: "商品セット",
        key: ItemKey::Id,
        read_scope: Scope::Named("product_sets-read"),
        write_scope: Some(Scope::Named("product_sets-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "product_stock",
        label: "在庫",
        key: ItemKey::ProductNo,
        read_scope: Scope::Named("product_stock-read"),
        write_scope: Some(Scope::Named("product_stock-write")),
        ops: NO_CREATE,
    },
    Resource {
        name: "products",
        label: "商品基本",
        key: ItemKey::Id,
        read_scope: Scope::Named("products-read"),
        write_scope: Some(Scope::Named("products-write")),
        ops: NO_DELETE,
    },
    Resource {
        name: "script_tags",
        label: "スクリプトタグ",
        key: ItemKey::Id,
        read_scope: Scope::Named("script_tags-read"),
        write_scope: Some(Scope::Named("script_tags-write")),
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
        read_scope: Scope::Named("shipping_groups-read"),
        write_scope: None,
        ops: LIST_GET,
    },
    Resource {
        name: "user",
        label: "アカウント情報",
        key: ItemKey::None,
        read_scope: Scope::Named("user-read"),
        write_scope: None,
        ops: LIST_GET,
    },
    Resource {
        name: "view_groups",
        label: "表示グループ",
        key: ItemKey::Id,
        read_scope: Scope::Named("view_groups-read"),
        write_scope: None,
        ops: LIST_GET,
    },
    Resource {
        name: "webhooks",
        label: "Webhook",
        key: ItemKey::Id,
        read_scope: Scope::Named("webhooks-read"),
        write_scope: Some(Scope::Named("webhooks-write")),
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
        assert_eq!(r.read_scope, Scope::Named("product_stock-read"));
        assert_eq!(r.write_scope, Some(Scope::Named("product_stock-write")));
    }

    #[test]
    fn products_support_every_op_but_delete() {
        let r = resource("products");
        assert_eq!(r.key, ItemKey::Id);
        assert_eq!(
            r.ops,
            [Op::List, Op::Get, Op::Update, Op::UpdateMany, Op::Create]
        );
        assert_eq!(r.write_scope, Some(Scope::Named("products-write")));
    }

    #[test]
    fn orders_cannot_be_created() {
        let r = resource("orders");
        assert_eq!(r.ops, [Op::List, Op::Get, Op::Update, Op::UpdateMany]);
        let err = r.require(Op::Create).unwrap_err();
        assert!(matches!(err, Error::Usage(_)));
        assert!(
            err.to_string().contains("list, get, update, update-many"),
            "{err}"
        );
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
        assert_eq!(r.read_scope, Scope::Named("estimates-read"));
        assert_eq!(r.write_scope, None);
    }

    #[test]
    fn order_statuses_have_no_documented_scope() {
        let r = resource("order_statuses");
        assert_eq!(r.key, ItemKey::Id);
        assert_eq!(r.read_scope, Scope::Undocumented);
        assert_eq!(r.write_scope, Some(Scope::Undocumented));
    }

    #[test]
    fn user_takes_no_key() {
        let r = resource("user");
        assert_eq!(r.key, ItemKey::None);
        assert_eq!(r.ops, [Op::List, Op::Get]);
        assert_eq!(r.read_scope, Scope::Named("user-read"));
        assert_eq!(r.write_scope, None);
    }

    #[test]
    fn write_scope_exists_exactly_when_a_write_op_exists() {
        for r in RESOURCES {
            let writes = r.ops.iter().any(|op| op.is_write());
            assert_eq!(r.write_scope.is_some(), writes, "{}", r.name);
        }
    }

    #[test]
    fn unknown_resource_is_a_usage_error() {
        assert!(matches!(find("nope"), Err(Error::Usage(_))));
    }
}
