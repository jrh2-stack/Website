CREATE TABLE direct_messages (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sender_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    recipient_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- ChaCha20-Poly1305 ciphertext, hex-encoded; never stored as plaintext
    body_enc     TEXT NOT NULL,
    sent_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    read_at      TIMESTAMPTZ,
    CHECK (sender_id <> recipient_id)
);

CREATE INDEX idx_dm_sender    ON direct_messages (sender_id, sent_at DESC);
CREATE INDEX idx_dm_recipient ON direct_messages (recipient_id, sent_at DESC);
