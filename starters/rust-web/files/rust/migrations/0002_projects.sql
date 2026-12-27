CREATE TABLE projects (
    id uuid PRIMARY KEY,
    tenant_id uuid NOT NULL REFERENCES tenants (id),
    name text NOT NULL,
    is_archived boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT uq_projects_tenant_id_name UNIQUE (tenant_id, name)
);

-- The list of one tenant, newest first, stays fast whatever the others have.
CREATE INDEX ix_projects_tenant_id_id ON projects (tenant_id, id);
