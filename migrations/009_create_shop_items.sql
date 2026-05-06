CREATE TABLE shop_items (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name         TEXT NOT NULL,
    description  TEXT,
    price_cents  BIGINT NOT NULL CHECK (price_cents >= 0),
    item_type    TEXT NOT NULL CHECK (item_type IN ('digital', 'physical')),
    stock        INT,
    image_url    TEXT,
    is_available BOOLEAN NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_shop_items_type ON shop_items (item_type, is_available);
