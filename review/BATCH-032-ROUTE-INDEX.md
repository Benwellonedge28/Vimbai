# Batch 032: service and alias compatibility contracts

126 groups by shared declared handler, HTTP method and selector; 174 unique literal method/path registrations in selected operational families. Shared handler is not proof of equal runtime behavior. Test status: NotRun.

| Contract | Registered addresses |
|---|---|
| [GET get_tax_compliance_summary](batch-032-routes/regulatory-get-get_tax_compliance_summary.md) | `/compliance-summary` |
| [POST reconcile_ledger_control_account](batch-032-routes/reconciliation-post-reconcile_ledger_control_account.md) | `/reconcile/:account_type` |
| [GET list_reconciliation_reports](batch-032-routes/reconciliation-get-list_reconciliation_reports.md) | `/reports` |
| [POST reconcile_control_account](batch-032-routes/reconciliation-post-reconcile_control_account.md) | `/reconcile` |
| [POST post_alerts_evaluate](batch-032-routes/alerts-post-post_alerts_evaluate.md) | `/alerts/evaluate` |
| [GET get_alert_stats](batch-032-routes/alerts-get-get_alert_stats.md) | `/alerts/stats`, `/stats` |
| [POST post_alert](batch-032-routes/alerts-post-post_alert.md) | `/alerts` |
| [GET get_alerts](batch-032-routes/alerts-get-get_alerts.md) | `/alerts` |
| [GET get_alert](batch-032-routes/alerts-get-get_alert.md) | `/alerts/:alert_id` |
| [PUT put_alert_acknowledge](batch-032-routes/alerts-put-put_alert_acknowledge.md) | `/alerts/:alert_id/acknowledge` |
| [PUT put_alert_resolve](batch-032-routes/alerts-put-put_alert_resolve.md) | `/alerts/:alert_id/resolve` |
| [PUT put_alert_dismiss](batch-032-routes/alerts-put-put_alert_dismiss.md) | `/alerts/:alert_id/dismiss` |
| [POST post_alert_rule](batch-032-routes/alerts-post-post_alert_rule.md) | `/rules` |
| [GET get_alert_rules](batch-032-routes/alerts-get-get_alert_rules.md) | `/rules` |
| [GET get_alert_rule](batch-032-routes/alerts-get-get_alert_rule.md) | `/rules/:rule_id` |
| [PUT put_alert_rule](batch-032-routes/alerts-put-put_alert_rule.md) | `/rules/:rule_id` |
| [DELETE put_alert_rule_delete](batch-032-routes/alerts-delete-put_alert_rule_delete.md) | `/rules/:rule_id` |
| [POST post_alert_trigger](batch-032-routes/alerts-post-post_alert_trigger.md) | `/trigger/:rule_id` |
| [POST post_notifications_batch](batch-032-routes/notifications-post-post_notifications_batch.md) | `/notifications/batch`, `/notifications/notifications/batch` |
| [POST post_notification](batch-032-routes/notifications-post-post_notification.md) | `/notifications`, `/notifications/notifications` |
| [GET get_inbox](batch-032-routes/notifications-get-get_inbox.md) | `/notifications/:id` |
| [DELETE delete_one_notification](batch-032-routes/notifications-delete-delete_one_notification.md) | `/notifications/:id`, `/notifications/notifications/:id` |
| [PUT put_notification_read](batch-032-routes/notifications-put-put_notification_read.md) | `/notifications/:id/read`, `/notifications/notifications/:id/read` |
| [PUT put_notifications_read_all](batch-032-routes/notifications-put-put_notifications_read_all.md) | `/notifications/:id/read-all`, `/notifications/notifications/:id/read-all` |
| [GET get_notification_preferences](batch-032-routes/notifications-get-get_notification_preferences.md) | `/preferences/:user_id`, `/notifications/preferences/:user_id` |
| [PUT put_notification_preferences](batch-032-routes/notifications-put-put_notification_preferences.md) | `/preferences/:user_id`, `/notifications/preferences/:user_id` |
| [GET get_notification_templates](batch-032-routes/notifications-get-get_notification_templates.md) | `/notification-templates`, `/notifications/templates` |
| [GET get_notification_template](batch-032-routes/notifications-get-get_notification_template.md) | `/notification-templates/:name`, `/notifications/templates/:name` |
| [POST post_notification_template_send](batch-032-routes/notifications-post-post_notification_template_send.md) | `/notification-templates/:name/send`, `/notifications/templates/:name/send` |
| [POST post_workflow_notify](batch-032-routes/notifications-post-post_workflow_notify.md) | `/workflow/:workflow_id/notify`, `/notifications/workflow/:workflow_id/notify` |
| [POST post_approval_notify](batch-032-routes/notifications-post-post_approval_notify.md) | `/approval/:approval_id/notify`, `/notifications/approval/:approval_id/notify` |
| [GET get_notification_stats](batch-032-routes/notifications-get-get_notification_stats.md) | `/notification-stats`, `/notifications/stats` |
| [POST post_webhook_endpoint](batch-032-routes/webhooks-post-post_webhook_endpoint.md) | `/endpoints` |
| [GET get_webhook_endpoints](batch-032-routes/webhooks-get-get_webhook_endpoints.md) | `/endpoints/:company_id` |
| [POST post_webhook_dispatch](batch-032-routes/webhooks-post-post_webhook_dispatch.md) | `/dispatch/:company_id` |
| [GET get_webhook_deliveries](batch-032-routes/webhooks-get-get_webhook_deliveries.md) | `/deliveries/:endpoint_id` |
| [POST post_cache_entry](batch-032-routes/cache-post-post_cache_entry.md) | `/cache`, `/cache/cache` |
| [DELETE delete_whole_cache](batch-032-routes/cache-delete-delete_whole_cache.md) | `/cache`, `/cache/cache` |
| [GET get_cache_entry](batch-032-routes/cache-get-get_cache_entry.md) | `/cache/:key`, `/cache/cache/:key` |
| [DELETE delete_cache_entry](batch-032-routes/cache-delete-delete_cache_entry.md) | `/cache/:key`, `/cache/cache/:key` |
| [GET get_cache_stats](batch-032-routes/cache-get-get_cache_stats.md) | `/cache-stats`, `/cache/stats` |
| [GET get_workflow_definitions](batch-032-routes/workflow-get-get_workflow_definitions.md) | `/workflow-definitions` |
| [POST post_workflow_definition](batch-032-routes/workflow-post-post_workflow_definition.md) | `/workflow-definitions` |
| [GET get_workflow_definition](batch-032-routes/workflow-get-get_workflow_definition.md) | `/workflow-definitions/:id` |
| [PUT put_workflow_definition](batch-032-routes/workflow-put-put_workflow_definition.md) | `/workflow-definitions/:id` |
| [DELETE delete_workflow_definition](batch-032-routes/workflow-delete-delete_workflow_definition.md) | `/workflow-definitions/:id` |
| [POST post_workflow_start](batch-032-routes/workflow-post-post_workflow_start.md) | `/workflow-definitions/:id/start` |
| [POST post_workflow_instance](batch-032-routes/workflow-post-post_workflow_instance.md) | `/workflow-instances` |
| [GET get_workflow_instance](batch-032-routes/workflow-get-get_workflow_instance.md) | `/workflow-instances/:id` |
| [PUT put_workflow_instance](batch-032-routes/workflow-put-put_workflow_instance.md) | `/workflow-instances/:id` |
| [DELETE delete_workflow_instance](batch-032-routes/workflow-delete-delete_workflow_instance.md) | `/workflow-instances/:id` |
| [POST post_workflow_complete](batch-032-routes/workflow-post-post_workflow_complete.md) | `/workflow-instances/:id/complete` |
| [GET get_automation_runs](batch-032-routes/automation-get-get_automation_runs.md) | `/automation/executions`, `/automation-executions` |
| [GET get_automation_run](batch-032-routes/automation-get-get_automation_run.md) | `/automation/executions/:execution_id`, `/automation-executions/:id` |
| [GET get_orchestrations](batch-032-routes/workflow-get-get_orchestrations.md) | `/workflows` |
| [POST post_orchestration](batch-032-routes/workflow-post-post_orchestration.md) | `/workflows` |
| [GET get_orchestration](batch-032-routes/workflow-get-get_orchestration.md) | `/workflows/:id` |
| [DELETE delete_orchestration](batch-032-routes/workflow-delete-delete_orchestration.md) | `/workflows/:id` |
| [POST post_orchestration_run](batch-032-routes/workflow-post-post_orchestration_run.md) | `/workflows/:id/execute` |
| [POST post_orchestration_rollback](batch-032-routes/workflow-post-post_orchestration_rollback.md) | `/workflows/:id/compensate` |
| [GET get_automations](batch-032-routes/automation-get-get_automations.md) | `/automation-rules`, `/automation/rules` |
| [POST post_automation](batch-032-routes/automation-post-post_automation.md) | `/automation-rules`, `/automation/rules` |
| [GET get_automation](batch-032-routes/automation-get-get_automation.md) | `/automation-rules/:id`, `/automation/rules/:id` |
| [DELETE delete_automation](batch-032-routes/automation-delete-delete_automation.md) | `/automation-rules/:id`, `/automation/rules/:id` |
| [POST toggle_automation](batch-032-routes/automation-post-toggle_automation.md) | `/automation-rules/:id/toggle`, `/automation/rules/:id/toggle` |
| [POST post_automation_standard_rules](batch-032-routes/automation-post-post_automation_standard_rules.md) | `/automation/standard-rules` |
| [POST post_automation_run](batch-032-routes/automation-post-post_automation_run.md) | `/automation/rules/:id/execute`, `/automation/execute/:rule_id`, `/automation-rules/:id/execute` |
| [GET get_benchmark_metrics](batch-032-routes/observability-get-get_benchmark_metrics.md) | `/metrics` |
| [POST post_benchmark_metric](batch-032-routes/observability-post-post_benchmark_metric.md) | `/metrics` |
| [POST post_backup](batch-032-routes/recovery-post-post_backup.md) | `/backup` |
| [GET get_backups](batch-032-routes/recovery-get-get_backups.md) | `/backups` |
| [GET get_backup](batch-032-routes/recovery-get-get_backup.md) | `/backups/:id` |
| [DELETE delete_backup](batch-032-routes/recovery-delete-delete_backup.md) | `/backups/:id` |
| [POST post_backup_restore](batch-032-routes/recovery-post-post_backup_restore.md) | `/backups/:id/restore`, `/encrypted-backup/backup/:backup_id/restore`, `/backup/:backup_id/restore` |
| [GET get_restores](batch-032-routes/recovery-get-get_restores.md) | `/restores` |
| [GET get_dimensions](batch-032-routes/data-get-get_dimensions.md) | `/dimensions` |
| [POST post_dimension](batch-032-routes/data-post-post_dimension.md) | `/dimensions` |
| [POST post_warehouse_query](batch-032-routes/data-post-post_warehouse_query.md) | `/query` |
| [GET get_warehouse_loads](batch-032-routes/data-get-get_warehouse_loads.md) | `/etl` |
| [POST post_warehouse_load](batch-032-routes/data-post-post_warehouse_load.md) | `/etl` |
| [GET get_pipelines](batch-032-routes/data-get-get_pipelines.md) | `/pipelines` |
| [POST post_pipeline](batch-032-routes/data-post-post_pipeline.md) | `/pipelines` |
| [GET get_pipeline](batch-032-routes/data-get-get_pipeline.md) | `/pipelines/:id` |
| [DELETE delete_pipeline](batch-032-routes/data-delete-delete_pipeline.md) | `/pipelines/:id` |
| [POST post_pipeline_run](batch-032-routes/data-post-post_pipeline_run.md) | `/pipelines/:id/run` |
| [GET get_bus_health](batch-032-routes/events-get-get_bus_health.md) | `/bus/health` |
| [GET get_bus_metrics](batch-032-routes/events-get-get_bus_metrics.md) | `/bus/metrics`, `/message-bus/metrics` |
| [GET get_bus_event_types](batch-032-routes/events-get-get_bus_event_types.md) | `/event-types`, `/message-bus/event-types` |
| [GET get_bus_events](batch-032-routes/events-get-get_bus_events.md) | `/bus/events`, `/message-bus/events` |
| [POST post_bus_publish](batch-032-routes/events-post-post_bus_publish.md) | `/bus/events/publish`, `/message-bus/events/publish` |
| [POST post_bus_publish_type](batch-032-routes/events-post-post_bus_publish_type.md) | `/bus/events/:event_type/publish`, `/message-bus/events/:event_type/publish` |
| [GET get_bus_event](batch-032-routes/events-get-get_bus_event.md) | `/bus/events/:id`, `/message-bus/events/:id` |
| [GET get_bus_event_deliveries](batch-032-routes/events-get-get_bus_event_deliveries.md) | `/bus/events/:id/deliveries`, `/message-bus/events/:id/deliveries` |
| [GET get_bus_subscriptions](batch-032-routes/events-get-get_bus_subscriptions.md) | `/bus/event-subscriptions`, `/message-bus/subscriptions` |
| [POST post_bus_subscription](batch-032-routes/events-post-post_bus_subscription.md) | `/bus/event-subscriptions`, `/message-bus/subscriptions` |
| [GET get_bus_subscription](batch-032-routes/events-get-get_bus_subscription.md) | `/bus/event-subscriptions/:id`, `/message-bus/subscriptions/:id` |
| [DELETE delete_bus_subscription](batch-032-routes/events-delete-delete_bus_subscription.md) | `/bus/event-subscriptions/:id`, `/message-bus/subscriptions/:id` |
| [POST post_bus_trigger_journal](batch-032-routes/events-post-post_bus_trigger_journal.md) | `/bus/trigger/journal-entry-created`, `/message-bus/trigger/journal-entry-created` |
| [POST post_bus_trigger_variance](batch-032-routes/events-post-post_bus_trigger_variance.md) | `/bus/trigger/budget-variance-alert`, `/message-bus/trigger/budget-variance-alert` |
| [POST post_bus_trigger_flagged](batch-032-routes/events-post-post_bus_trigger_flagged.md) | `/bus/trigger/transaction-flagged`, `/message-bus/trigger/transaction-flagged` |
| [POST post_bus_trigger_approval](batch-032-routes/events-post-post_bus_trigger_approval.md) | `/bus/trigger/approval-requested`, `/message-bus/trigger/approval-requested` |
| [POST post_regulation](batch-032-routes/regulatory-post-post_regulation.md) | `/regulations`, `/regulatory-compliance/regulations` |
| [GET get_regulations](batch-032-routes/regulatory-get-get_regulations.md) | `/regulations/:company` |
| [POST post_regulation_status](batch-032-routes/regulatory-post-post_regulation_status.md) | `/regulations/:id/update`, `/regulatory-compliance/regulations/:reg_id/update` |
| [GET get_regulation_dashboard](batch-032-routes/regulatory-get-get_regulation_dashboard.md) | `/regulation-dashboard`, `/regulatory-compliance/dashboard` |
| [POST post_audit_event](batch-032-routes/audit-post-post_audit_event.md) | `/events` |
| [GET list_audit_events](batch-032-routes/audit-get-list_audit_events.md) | `/events` |
| [GET get_audit_event](batch-032-routes/audit-get-get_audit_event.md) | `/events/:id` |
| [POST post_compliance_monitor](batch-032-routes/regulatory-post-post_compliance_monitor.md) | `/compliance/monitor` |
| [POST post_compliance_sox](batch-032-routes/regulatory-post-post_compliance_sox.md) | `/compliance/sox` |
| [POST post_compliance_gdpr](batch-032-routes/regulatory-post-post_compliance_gdpr.md) | `/compliance/gdpr` |
| [POST post_compliance_report](batch-032-routes/regulatory-post-post_compliance_report.md) | `/compliance/report` |
| [POST post_bank_webhook](batch-032-routes/banking-ingress-post-post_bank_webhook.md) | `/webhooks/:provider` |
| [POST post_rate_alert](batch-032-routes/market-alerts-post-post_rate_alert.md) | `/alerts/rate` |
| [POST post_bank_auto_match](batch-032-routes/reconciliation-post-post_bank_auto_match.md) | `/reconcile/:reconciliation_id/auto-match` |
| [POST post_bank_adjustments](batch-032-routes/reconciliation-post-post_bank_adjustments.md) | `/reconcile/:reconciliation_id/post-adjustments` |
| [GET get_regulations_listed](batch-032-routes/regulatory-get-get_regulations_listed.md) | `/regulatory-compliance/regulations` |
| [GET get_audit_types](batch-032-routes/regulatory-get-get_audit_types.md) | `/audit-engagement/audit-types` |
| [POST post_engagement](batch-032-routes/regulatory-post-post_engagement.md) | `/audit-engagement/engagements` |
| [GET list_engagements](batch-032-routes/regulatory-get-list_engagements.md) | `/audit-engagement/engagements/:company_id` |
| [PUT put_engagement_status](batch-032-routes/regulatory-put-put_engagement_status.md) | `/audit-engagement/engagements/:engagement_id/status` |
| [POST post_engagement_finding](batch-032-routes/regulatory-post-post_engagement_finding.md) | `/audit-engagement/engagements/:engagement_id/findings` |
| [PUT put_finding_remediate](batch-032-routes/regulatory-put-put_finding_remediate.md) | `/audit-engagement/findings/:finding_id/remediate` |
| [GET get_audit_report](batch-032-routes/regulatory-get-get_audit_report.md) | `/audit-engagement/report/:engagement_id` |
| [GET get_my_inbox](batch-032-routes/notifications-get-get_my_inbox.md) | `/notifications/notifications` |
| [GET get_my_notification](batch-032-routes/notifications-get-get_my_notification.md) | `/notifications/notifications/:id` |
