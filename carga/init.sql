CREATE TABLE members (
    id bigserial PRIMARY KEY,
    name varchar(255) NOT NULL,
    email varchar(255) NOT NULL UNIQUE,
    created_at timestamp(6) NOT NULL DEFAULT now(),
    updated_at timestamp(6) NOT NULL DEFAULT now()
);
INSERT INTO members (name, email)
SELECT 'Membro ' || n, 'membro' || n || '@example.com' FROM generate_series(1, 100000) AS n;
