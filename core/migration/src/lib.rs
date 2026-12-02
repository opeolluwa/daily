mod m20260217_143820_create_snippet_table;
mod m20260217_150510_create_sync_queue_table;
mod m20260218_110352_create_note_table;
mod m20260218_110353_create_note_category_table;
mod m20260218_171131_create_todo_table;
mod m20260218_204212_create_bookmarks_table;
mod m20260219_214114_add_due_time_to_todo;
mod m20260221_065202_create_reminder_table;
mod m20260221_065819_create_recycle_bin;
mod m20260221_065938_create_user_preference_table;
mod m20260224_214545_create_workspaces;
mod m20260224_220314_add_workspace_id_to_snippet_entities;
mod m20260224_221032_add_workspace_id_to_notes_entities;
mod m20260224_221334_add_workspace_id_to_todo_entities;
mod m20260224_221502_add_workspace_id_to_bookmark_entities;
mod m20260224_221622_add_workspace_id_to_reminder_entities;
mod m20260224_221707_add_workspace_id_to_recycle_bin_entities;
mod m20260225_221818_drop_notes_new;
mod m20260226_063044_make_notes_categories_optional;
mod m20260226_064924_drop_notes_new;
mod m20260304_080239_create_default_workspace;
mod m20260314_150343_create_trigger_for_bookmarks;
mod m20260327_000000_add_workspace_id_to_user_preference;
mod m20260331_000000_add_workspace_flags;
mod m20260403_000000_add_workspace_security;
mod m20260501_000000_fix_sync_queue_uuid_triggers;
mod m20260518_000000_remove_email_unique_constraint_from_user_preference;
mod m20260527_110010_rename_user_preference_table_to_workspace_preference;
mod m20260527_110634_create_user_preference_table;
mod m20260527_171026_remove_email_from_workspace_preference;
mod m20260528_132342_notification;
mod m20260528_200000_add_workspace_and_is_read_to_notifications;
mod m20260824_000000_create_workspace_members;
mod m20260824_100000_rename_workspace_preference_to_workspace_profile;
mod m20260824_210059_link_user_to_workspaces;
mod m20260824_210439_create_user_table;
mod m20260824_211120_fk_user_to_workspaces;
mod m20260825_000000_create_one_time_passwords_table;
mod m20260825_000001_create_countries_table;
mod m20260825_000002_create_revoked_tokens_table;
mod m20260825_000003_create_invitations_table;
// mod m20260825_000004_add_password_to_user_table;
mod m20260826_000000_add_user_identifier_to_workspaces;
mod m20260901_000000_rebuild_todo_with_due_time;
mod m20261105_000000_create_paste_bins;
mod m20261105_100000_drop_sync_queue;
mod m20261108_113612_add_status_to_tasks;
mod m20261111_000000_create_whiteboards;
mod m20261112_000000_rename_todo_table_to_task;
mod m20261112_100000_add_remote_url_to_whiteboard_files;
mod m20261113_000000_add_recurrence_type_to_reminder;
mod m20261113_100000_add_end_date_to_reminder;
mod m20261114_000000_sync_foundation;
mod m20261115_000000_workspace_tombstones;
mod m20261116_000000_switch_identifiers_to_ulid;
mod m20261116_100000_backfill_sync_queue;
mod m20261116_200000_widen_otp_code_column;
mod m20261116_300000_fix_recycle_bin_todo_item_type;
mod m20261118_000000_create_notification_settings;
mod m20261118_100000_merge_profile_tables;
mod m20261118_200000_create_backup_settings;
pub mod m20261127_134554_create_task_category_table;
mod m20261127_134557_add_category_to_task;
mod m20261127_234037_create_task_subtasks;
mod m20261128_000000_remove_task_category;
mod m20261201_095713_create_security_questions_table;
mod m20261202_000000_make_pk_fk_varchar_36;
pub use sea_orm_migration::prelude::*;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260217_143820_create_snippet_table::Migration),
            Box::new(m20260217_150510_create_sync_queue_table::Migration),
            Box::new(m20260218_110352_create_note_table::Migration),
            Box::new(m20260218_110353_create_note_category_table::Migration),
            Box::new(m20260218_171131_create_todo_table::Migration),
            Box::new(m20260218_204212_create_bookmarks_table::Migration),
            Box::new(m20260219_214114_add_due_time_to_todo::Migration),
            Box::new(m20260221_065202_create_reminder_table::Migration),
            Box::new(m20260221_065819_create_recycle_bin::Migration),
            Box::new(m20260221_065938_create_user_preference_table::Migration),
            Box::new(m20260224_214545_create_workspaces::Migration),
            Box::new(m20260224_220314_add_workspace_id_to_snippet_entities::Migration),
            Box::new(m20260224_221032_add_workspace_id_to_notes_entities::Migration),
            Box::new(m20260224_221334_add_workspace_id_to_todo_entities::Migration),
            Box::new(m20260224_221502_add_workspace_id_to_bookmark_entities::Migration),
            Box::new(m20260224_221622_add_workspace_id_to_reminder_entities::Migration),
            Box::new(m20260224_221707_add_workspace_id_to_recycle_bin_entities::Migration),
            Box::new(m20260225_221818_drop_notes_new::Migration),
            Box::new(m20260226_063044_make_notes_categories_optional::Migration),
            Box::new(m20260226_064924_drop_notes_new::Migration),
            Box::new(m20260304_080239_create_default_workspace::Migration),
            Box::new(m20260314_150343_create_trigger_for_bookmarks::Migration),
            Box::new(m20260327_000000_add_workspace_id_to_user_preference::Migration),
            Box::new(m20260331_000000_add_workspace_flags::Migration),
            Box::new(m20260403_000000_add_workspace_security::Migration),
            Box::new(m20260501_000000_fix_sync_queue_uuid_triggers::Migration),
            Box::new(m20260518_000000_remove_email_unique_constraint_from_user_preference::Migration),
            Box::new(m20260527_110010_rename_user_preference_table_to_workspace_preference::Migration),
            Box::new(m20260527_110634_create_user_preference_table::Migration),
            Box::new(m20260527_171026_remove_email_from_workspace_preference::Migration),
            Box::new(m20260528_132342_notification::Migration),
            Box::new(m20260528_200000_add_workspace_and_is_read_to_notifications::Migration),
            Box::new(m20260824_000000_create_workspace_members::Migration),
            Box::new(m20260824_100000_rename_workspace_preference_to_workspace_profile::Migration),
            Box::new(m20260824_210059_link_user_to_workspaces::Migration),
            Box::new(m20260824_210439_create_user_table::Migration),
            Box::new(m20260824_211120_fk_user_to_workspaces::Migration),
            Box::new(m20260825_000000_create_one_time_passwords_table::Migration),
            Box::new(m20260825_000001_create_countries_table::Migration),
            Box::new(m20260825_000002_create_revoked_tokens_table::Migration),
            Box::new(m20260825_000003_create_invitations_table::Migration),
            // Box::new(m20260825_000004_add_password_to_user_table::Migration),
            Box::new(m20260826_000000_add_user_identifier_to_workspaces::Migration),
            Box::new(m20260901_000000_rebuild_todo_with_due_time::Migration),
            Box::new(m20261105_000000_create_paste_bins::Migration),
            Box::new(m20261105_100000_drop_sync_queue::Migration),
            Box::new(m20261108_113612_add_status_to_tasks::Migration),
            Box::new(m20261111_000000_create_whiteboards::Migration),
            Box::new(m20261112_000000_rename_todo_table_to_task::Migration),
            Box::new(m20261112_100000_add_remote_url_to_whiteboard_files::Migration),
            Box::new(m20261113_000000_add_recurrence_type_to_reminder::Migration),
            Box::new(m20261113_100000_add_end_date_to_reminder::Migration),
            Box::new(m20261114_000000_sync_foundation::Migration),
            Box::new(m20261115_000000_workspace_tombstones::Migration),
            Box::new(m20261116_000000_switch_identifiers_to_ulid::Migration),
            Box::new(m20261116_100000_backfill_sync_queue::Migration),
            Box::new(m20261116_200000_widen_otp_code_column::Migration),
            Box::new(m20261116_300000_fix_recycle_bin_todo_item_type::Migration),
            Box::new(m20261118_000000_create_notification_settings::Migration),
            Box::new(m20261118_100000_merge_profile_tables::Migration),
            Box::new(m20261118_200000_create_backup_settings::Migration),
            Box::new(m20261127_134554_create_task_category_table::Migration),
            Box::new(m20261127_134557_add_category_to_task::Migration),
            Box::new(m20261127_234037_create_task_subtasks::Migration),
            Box::new(m20261128_000000_remove_task_category::Migration),
            Box::new(m20261201_095713_create_security_questions_table::Migration),
            Box::new(m20261202_000000_make_pk_fk_varchar_36::Migration)
        ]
    }
}
