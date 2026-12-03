-- ADR-2228 — remove the telemetry analysis views and helpers. Nothing else depends on them.
DROP VIEW IF EXISTS telemetry_trajectory_features;
DROP VIEW IF EXISTS telemetry_label_bigrams;
DROP VIEW IF EXISTS telemetry_label_outcomes;
DROP VIEW IF EXISTS telemetry_steps_clean;
DROP FUNCTION IF EXISTS telemetry_wilson_lower(bigint, bigint);
DROP FUNCTION IF EXISTS telemetry_try_jsonb(text);
