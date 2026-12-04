# CORE-SMART — English (en-US) base locale.
# This is the reference catalogue: every other locale must define the same ids.

app-name = CORE-SMART
app-tagline = Strategic project command center

nav-dashboard = Dashboard
nav-decisions = Decisions
nav-current-plan = Current plan
nav-blockers = Blockers
nav-reports = Reports

action-open-workspace = Open workspace
action-inspect = Inspect
action-switch-locale = فارسی
action-apply-proposal = Apply proposal
action-reject-proposal = Reject proposal

status-ok = Present
status-missing = Missing
status-proposed = Proposed

error-manifest-not-found = No coresmart.toml was found in this folder.
error-unsafe-path = The manifest declares an unsafe path.

hub-recent = Recent workspaces
hub-recent-empty = No recent workspaces yet
hub-recent-hint = Paths are not stored; choose the folder again to reopen.
hub-back = Back
hub-bindings = Bindings
hub-status = Status
hub-diagnostics = Diagnostics
hub-no-diagnostics = No diagnostics
hub-binding-count = { $present } present, { $missing } missing
error-open-workspace = Could not open this workspace.
decision-title = Decision form
decision-binding = Binding
decision-preview = Diff preview
action-propose = Create proposal
action-approve = Approve and apply
decision-created = Proposal
error-decision-stale = The file changed after the proposal; nothing was written.
error-decision-not-found = Proposal not found.
error-decision-not-pending = The proposal is no longer pending.
error-decision-failed = Could not complete the decision.
action-review = Review queue
review-title = Review queue
review-proposals = Proposals
review-audit = Audit log
review-empty = No proposals yet
status-pending = Pending
status-applied = Applied
status-stale = Stale
status-rejected = Rejected
audit-proposed = Proposed
audit-applied = Applied
audit-stale = Stale
audit-rejected = Rejected
action-new-manifest = New manifest
wizard-title = Manifest wizard
wizard-name = Project name
wizard-lang = Content language
wizard-packs = Method packs
wizard-bindings = Bindings
wizard-build = Validate and preview
wizard-save = Save in CORE-SMART Data
wizard-export = Export to project (opt-in)
wizard-empty = No bindings yet
error-wizard = Could not complete the wizard.

action-cockpit = Strategic cockpit
cockpit-title = Strategic cockpit
cockpit-counts = { $fresh } fresh, { $stale } stale, { $unknown } unknown
cockpit-entries = { $count } entries
cockpit-date = date: { $date }
cockpit-slot-current-plan = Current plan
cockpit-slot-current-point = Current point
cockpit-slot-problems = Problems
cockpit-slot-obstacles = Obstacles
cockpit-slot-decisions = Decisions
cockpit-slot-tasks = Tasks
cockpit-slot-reports = Reports
freshness-fresh = Fresh
freshness-stale = Stale
freshness-unknown = Unknown
anomaly-missing-binding = Missing binding
anomaly-missing-file = Bound file is missing
anomaly-empty-slot = No content yet
error-cockpit-failed = Could not build the cockpit.

action-board = Task board
board-title = Task board
board-loading = Loading board...
board-card-count = { $count } cards
board-state-valid = Valid board
board-state-empty = No tasks in the bound table
board-state-missing-binding = No table binding with a status column
board-state-missing-file = Bound file is missing
board-state-missing-status-mapping = Status column is not mapped
board-state-malformed-table = The bound table is malformed
board-state-unreadable-file = The bound file could not be read
board-state-ambiguous-binding = Several status bindings are available
board-state-ambiguous-status-mapping = Status column is ambiguous
error-board = Could not load the task board.
