-- Versión 13: despliegues más robustos (ver services::deployment y nginx::sites).
-- Comando que prepara la vuelta a la versión anterior (p. ej. revertir migraciones); '' = ninguno.
ALTER TABLE deployments ADD COLUMN rollback_command TEXT NOT NULL DEFAULT '' CHECK (length(rollback_command) <= 1024);
-- Si el servicio no arranca tras un despliegue, volver solo a la versión anterior.
ALTER TABLE deployments ADD COLUMN auto_rollback INTEGER NOT NULL DEFAULT 1 CHECK (auto_rollback IN (0, 1));
-- Tiempo máximo de la preparación, en minutos (DEPLOY_TIMEOUT_*_MINUTES en shared).
ALTER TABLE deployments ADD COLUMN deploy_timeout_minutes INTEGER NOT NULL DEFAULT 30 CHECK (deploy_timeout_minutes BETWEEN 5 AND 180);
-- Tamaño máximo de una petición al sitio, en MiB; NULL = el de la plantilla.
ALTER TABLE sites ADD COLUMN max_body_mb INTEGER CHECK (max_body_mb IS NULL OR max_body_mb BETWEEN 1 AND 1024);
