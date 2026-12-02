use sea_orm::{ConnectionTrait, DbBackend};
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    fn use_transaction(&self) -> Option<bool> {
        Some(true)
    }

    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.get_database_backend() != DbBackend::Postgres {
            return Ok(());
        }

        manager
            .get_connection()
            .execute_unprepared(POSTGRES_UP)
            .await
            .map(|_| ())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}

const POSTGRES_UP: &str = r##"
CREATE TEMP TABLE _daily_pk_fk_cols (
    table_name text NOT NULL,
    column_name text NOT NULL,
    PRIMARY KEY (table_name, column_name)
) ON COMMIT DROP;

INSERT INTO _daily_pk_fk_cols(table_name, column_name)
SELECT DISTINCT c.relname, a.attname
FROM pg_constraint con
JOIN pg_class c ON c.oid = con.conrelid
JOIN pg_namespace n ON n.oid = c.relnamespace
JOIN LATERAL unnest(con.conkey) AS k(attnum) ON true
JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum = k.attnum
WHERE con.contype IN ('p', 'f') AND n.nspname = 'public'
ON CONFLICT DO NOTHING;

INSERT INTO _daily_pk_fk_cols(table_name, column_name) VALUES
    ('access_tokens', 'resource_identifier'),
    ('backup_settings', 'user_identifier'),
    ('notification_settings', 'user_identifier'),
    ('recycle_bin', 'item_id'),
    ('sync_log', 'record_identifier'),
    ('sync_log', 'workspace_identifier'),
    ('sync_queue', 'record_identifier'),
    ('sync_queue', 'workspace_identifier')
ON CONFLICT DO NOTHING;

DELETE FROM _daily_pk_fk_cols WHERE (table_name, column_name) IN (
    ('seaql_migrations', 'version'),
    ('orchard_migrations', 'version'),
    ('sync_meta', 'key'),
    ('sync_log', 'seq')
);

DELETE FROM _daily_pk_fk_cols pc
WHERE NOT EXISTS (
    SELECT 1
    FROM pg_attribute a
    JOIN pg_class c ON c.oid = a.attrelid
    JOIN pg_namespace n ON n.oid = c.relnamespace
    WHERE n.nspname = 'public'
      AND c.relname = pc.table_name
      AND a.attname = pc.column_name
      AND a.attnum > 0
      AND NOT a.attisdropped
);

CREATE TEMP TABLE _daily_pk_fk_fks ON COMMIT DROP AS
SELECT conrelid::regclass::text AS table_name,
       conname,
       pg_get_constraintdef(oid) AS definition
FROM pg_constraint
WHERE contype = 'f' AND connamespace = 'public'::regnamespace;

DO $$
DECLARE
    fk record;
BEGIN
    FOR fk IN SELECT * FROM _daily_pk_fk_fks LOOP
        EXECUTE format('ALTER TABLE %s DROP CONSTRAINT %I', fk.table_name, fk.conname);
    END LOOP;
END;
$$;

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN SELECT * FROM _daily_pk_fk_cols ORDER BY table_name, column_name LOOP
        EXECUTE format(
            'ALTER TABLE %I ALTER COLUMN %I TYPE varchar(36) USING %I::text',
            item.table_name, item.column_name, item.column_name
        );
    END LOOP;
END;
$$;

DO $$
DECLARE
    fk record;
BEGIN
    FOR fk IN SELECT * FROM _daily_pk_fk_fks LOOP
        EXECUTE format('ALTER TABLE %s ADD CONSTRAINT %I %s', fk.table_name, fk.conname, fk.definition);
    END LOOP;
END;
$$;
"##;
