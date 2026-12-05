use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub kind: Option<String>,
    pub metadata: Option<Metadata>,
    pub spec: Option<PodSpec>,
}

#[derive(Debug, Deserialize)]
pub struct Metadata {
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PodSpec {
    #[serde(rename = "runAsNonRoot")]
    pub run_as_non_root: Option<bool>,
    #[serde(default)]
    pub containers: Vec<Container>,
}

#[derive(Debug, Deserialize)]
pub struct Container {
    pub name: String,
    pub image: Option<String>,
}

#[derive(Debug)]
pub struct Finding {
    pub rule_id: &'static str,
    pub severity: &'static str,
    pub file: String,
    pub message: String,
}

pub fn check_manifest(path: &Path, content: &str) -> anyhow::Result<Vec<Finding>> {
    let doc: Manifest = serde_yaml::from_str(content)?;
    let mut findings = Vec::new();
    let file_str = path.display().to_string();

    if doc.kind.as_deref() != Some("Pod") {
        return Ok(findings);
    }

    if let Some(spec) = doc.spec {
        if spec.run_as_non_root != Some(true) {
            findings.push(Finding {
                rule_id: "KST001",
                severity: "ERROR",
                file: file_str.clone(),
                message: "Pod spec must explicitly set runAsNonRoot: true".to_string(),
            });
        }

        for container in spec.containers {
            let img = container.image.unwrap_or_default();
            if img.ends_with(":latest") || !img.contains(':') {
                findings.push(Finding {
                    rule_id: "KST002",
                    severity: "WARN",
                    file: file_str.clone(),
                    message: format!(
                        "Container '{}' uses mutable or untagged image '{}'",
                        container.name, img
                    ),
                });
            }
        }
    }

    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_missing_run_as_non_root_and_latest_tag() {
        let yaml = r#"
apiVersion: v1
kind: Pod
metadata:
  name: demo-pod
spec:
  containers:
    - name: app
      image: nginx:latest
"#;
        let findings = check_manifest(Path::new("pod.yaml"), yaml).expect("valid yaml");
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].rule_id, "KST001");
        assert_eq!(findings[0].severity, "ERROR");
        assert_eq!(findings[1].rule_id, "KST002");
        assert_eq!(findings[1].severity, "WARN");
    }

    #[test]
    fn passes_hardened_pod_manifest() {
        let yaml = r#"
apiVersion: v1
kind: Pod
metadata:
  name: safe-pod
spec:
  runAsNonRoot: true
  containers:
    - name: app
      image: ghcr.io/example/app:1.2.3
"#;
        let findings = check_manifest(Path::new("safe.yaml"), yaml).expect("valid yaml");
        assert!(findings.is_empty());
    }
}
