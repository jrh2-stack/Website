CREATE TABLE votes (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    target_type TEXT NOT NULL CHECK (target_type IN ('post', 'comment')),
    target_id   UUID NOT NULL,
    value       SMALLINT NOT NULL CHECK (value IN (-1, 1)),
    UNIQUE (user_id, target_type, target_id)
);

CREATE INDEX idx_votes_target ON votes (target_type, target_id);
