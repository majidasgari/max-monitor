#ifndef MAX_MONITOR_CORE_H
#define MAX_MONITOR_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct MmEngine MmEngine;

MmEngine* mm_engine_new(void);
void mm_engine_free(MmEngine* engine);

// Frees any string returned by mm_engine_* functions.
void mm_free_string(char* s);

// Polls live system metrics, GPU, storage, network, sensors, and process list as JSON.
char* mm_engine_poll_json(MmEngine* engine);

// Bitmask flags for lazy section-based polling.
#define MM_POLL_SENSORS   (1u << 0)
#define MM_POLL_CPU       (1u << 1)
#define MM_POLL_MEMORY    (1u << 2)
#define MM_POLL_GPU       (1u << 3)
#define MM_POLL_STORAGE   (1u << 4)
#define MM_POLL_NETWORK   (1u << 5)
#define MM_POLL_BATTERY   (1u << 6)
#define MM_POLL_PROCESSES (1u << 7)
#define MM_POLL_SPIKE     (1u << 8)

// Polls only the requested sections (plus sensors for temperature monitoring).
char* mm_engine_poll_section_json(MmEngine* engine, uint32_t mask);

// Returns detailed Process Inspector JSON for a given PID.
char* mm_engine_inspect_process_json(MmEngine* engine, int32_t pid);

// Process control actions: "terminate", "kill", "freeze", "resume".
// Returns JSON {"ok": bool, "error": "..."}.
char* mm_engine_process_action(int32_t pid, const char* action);

// Sets process nice value (-20..19).
char* mm_engine_set_nice(int32_t pid, int32_t nice_val);

// Sets CPU affinity mask (comma-separated core IDs, e.g. "0,1,2").
char* mm_engine_set_affinity(int32_t pid, const char* cores_csv);

// Applies cgroups v2 memory_max_mb (0 = unlimited) and cpu_max_pct (0 = unlimited) to PID.
char* mm_engine_set_cgroup_limit(int32_t pid, uint64_t memory_max_mb, uint32_t cpu_max_pct);

// Systemd services (scope: "user" or "system").
char* mm_engine_list_services_json(const char* scope);
char* mm_engine_service_action(const char* scope, const char* unit, const char* action);
char* mm_engine_service_logs_json(const char* scope, const char* unit, uint32_t lines);

// Boot analyzer (systemd-analyze blame).
char* mm_engine_boot_analyze_json(void);

// XDG Autostart entries.
char* mm_engine_list_autostart_json(void);
char* mm_engine_toggle_autostart(const char* filename, int32_t enabled);

// Docker / Podman containers.
char* mm_engine_list_containers_json(void);
char* mm_engine_container_action(const char* runtime, const char* id, const char* action);

// Open TCP/UDP ports mapped to owning processes.
char* mm_engine_list_ports_json(void);

// Spike Catcher history ring buffer JSON.
char* mm_engine_history_json(MmEngine* engine);

// Diagnostic Snapshot in Markdown.
char* mm_engine_diagnostic_markdown(MmEngine* engine);

// Categorized About This PC hardware/OS report JSON.
char* mm_engine_about_pc_json(void);

// System Logs (KSystemLog-style journalctl reader).
char* mm_engine_system_logs_json(const char* source, uint8_t max_priority, uint32_t lines);

#ifdef __cplusplus
}
#endif

#endif // MAX_MONITOR_CORE_H
