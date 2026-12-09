//! Tipos compartidos entre la aplicación de escritorio y el agente servidor.
//!
//! Este crate es el contrato de la API: cualquier cambio aquí debe romper la compilación del
//! cliente en lugar de fallar en tiempo de ejecución.

mod deployment;
mod env;
mod error;
mod host;
mod limits;
mod logs;
mod services;
mod site;

pub use deployment::{
    DEPLOY_TIMEOUT_DEFAULT_MINUTES, DEPLOY_TIMEOUT_MAX_MINUTES, DEPLOY_TIMEOUT_MIN_MINUTES,
    DeployKey, DeployKind, DeployRun, DeployStatus, GitHubAccess, RepositoryAccess, RepositoryRef,
    ServiceDeployment, SetGitHubAccess, UpdateDeployment,
};
pub use env::{EnvVariable, GlobalEnvironment, ServiceEnvironment, UpdateEnvironment};
pub use error::{ApiErrorBody, ErrorCode};
pub use host::{
    CpuInfo, DiskInfo, DiskKind, GpuInfo, HOST_PATH, HostInfo, MemoryInfo, NetworkInterface,
    OperatingSystem,
};
pub use limits::{Priority, ResourceLimits, ServiceLimits};
pub use logs::{LOG_BACKLOG_LINES, LogEndReason, LogEntry, LogEvent};
pub use services::{
    ActiveState, HostCapacity, LoadState, RegisterService, SERVICES_PATH, ServiceActionReport,
    ServiceOutcome, ServiceResources, ServiceStatusReport, ServiceSummary,
};
pub use site::{
    MAX_BODY_MB_MAX, MAX_BODY_MB_MIN, Site, SiteConfig, SiteRoute, SiteTemplate, TlsStatus,
};

use serde::{Deserialize, Serialize};

/// Nombre con el que se identifica el agente en `GET /api/v1/health`. El cliente lo comprueba para
/// distinguir el agente de cualquier otro servicio que escuche en el mismo puerto.
pub const AGENT_NAME: &str = "blacksmith-agent";

/// Ruta del estado del agente.
pub const HEALTH_PATH: &str = "/api/v1/health";

/// Estado básico reportado por el agente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStatus {
    pub name: String,
    pub version: String,
    pub status: ServiceStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    Ready,
}
