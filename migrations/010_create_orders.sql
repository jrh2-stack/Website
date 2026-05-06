CREATE TABLE orders (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id       UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    item_id       UUID NOT NULL REFERENCES shop_items(id),
    quantity      INT NOT NULL DEFAULT 1 CHECK (quantity > 0),
    total_cents   BIGINT NOT NULL CHECK (total_cents >= 0),
    status        TEXT NOT NULL CHECK (status IN ('pending','paid','shipped','delivered','cancelled'))
                  DEFAULT 'pending',
    shipping_addr JSONB,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_orders_user_id ON orders (user_id);
