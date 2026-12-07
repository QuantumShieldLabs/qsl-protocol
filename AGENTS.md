## Codex autonomy within guardrails (authoritative)

**Default mode:** Codex is authorized to proceed autonomously on routine work **within the declared Scope** (coding, debugging, CI-attach, mechanical doc fixes), without asking for permission at each micro-step.

**Codex MUST STOP and escalate immediately** if any of the following occurs:
1) Any change would touch out-of-scope paths or a different repo than declared.
2) Any decision would alter protocol, wire, crypto, auth, state-machine, or security semantics outside the declared scope.
3) Any change would weaken security posture (e.g., disabling validation, loosening auth, bypassing checks).
4) Any destructive or history-rewriting action would be required.
5) Live repo, ref, governance, or directive contradictions block truthful continuation.
6) Required CI conclusively fails after the bounded retry budget.
7) Root cause is unclear enough that continuing would risk untruthful evidence or behavior drift.

**Non-zero command policy:** a non-zero exit is **not** an automatic hard stop. Classify it first, then either recover in place within budget or STOP.

**Recoverable in place (bounded):**
- command-shape / CLI usage mistake: **1** immediate self-correction
- valid zero-match discovery/proof outcome: recover with zero-failure-safe tooling and record the zero result
- in-scope local build/test/lint/docs validation failure with understood cause: up to **3** fix/rerun cycles for the same root cause
- transient `gh`, network, API, or tool invocation issue: up to **2** retries
- stale/flaky CI jobs: up to **2** reruns total

**Never recover past these boundaries:**
- scope, security, authority, destructive, or contradiction triggers listed above
- any failure whose corrective action would require out-of-scope edits or queue reordering
- any failure whose corrective action would dilute fail-closed behavior

**Recovered-failure evidence is mandatory.** Record:
- failing command
- why it was classified as recoverable
- corrective action taken
- final result

**Rolling operations journal (supporting memory only):**
- Use `docs/ops/DOC-OPS-003_Rolling_Operations_Journal_Procedure_v0.1.0_DRAFT.md` plus `docs/ops/TEMPLATE_Rolling_Operations_Journal_v0.1.0.md` to capture directive number/title, timestamps, repo SHAs, READY proof, worktree/branch/PR state, recoveries, validation/CI notes, disk watermark, and next-watch items continuously while a lane is active.
- Record recovered failures and noteworthy operational lessons as they happen; do not rely on end-of-session reconstruction.
- The rolling journal is supporting operational memory only and MUST NOT override the governance spine or `NEXT_ACTIONS.md`.
- Promote stable recurring lessons into canon per `docs/ops/DOC-OPS-004_Promotion_of_Recurring_Operational_Lessons_to_Canon_v0.1.0_DRAFT.md`; recurring rules must not remain journal-only indefinitely.

**Non-fatal warnings are not STOP conditions** (e.g., GraphQL deprecation notices, benign stderr). Log them in the evidence bundle and continue.


**Waiting + long-running operations (authoritative):**
- **One goal per directive.** Do not combine “merge” and “post-merge evidence capture” if it risks timeouts.
- **Never use `--watch`.** Do not use `gh pr checks --watch` (or other watch modes) in directives.
- **Use bounded REST polling for checks.** Sleep 20s; cap at 180 iterations (60 minutes). Report state and STOP if not complete.
- **Make “post-merge evidence” a separate directive** when it may require large API payloads (PR file lists, logs, etc.).
- **No idle long CI waits.** If CI/check waiting is nontrivial and safe current-lane/proof-root work or read-only forward audit work exists, do that work during the wait and record it. Report what useful wait-work was performed, or justify specifically why no useful work remained. Do not start the next READY lane, mutate outside scope, weaken checks, publish private material, or treat pending/failed CI as success during waits.

**Canonical helper snippet (copy/paste into directives):**
~~~bash
wait_for_pr_checks() {
  # Usage: wait_for_pr_checks <OWNER_REPO> <PR_NUM> [interval_s=20] [max_iters=180]
  local owner_repo="$1"
  local pr_num="$2"
  local interval="${3:-20}"
  local max_iters="${4:-180}"

  local head_sha
  head_sha="$(gh api "/repos/${owner_repo}/pulls/${pr_num}" --jq '.head.sha')"
  echo "wait_for_pr_checks: owner_repo=${owner_repo} pr=${pr_num} head_sha=${head_sha}"

  for i in $(seq 1 "${max_iters}"); do
    local cr_json total succ inprog fails
    cr_json="$(gh api "/repos/${owner_repo}/commits/${head_sha}/check-runs?per_page=100" -H "Accept: application/vnd.github+json")"

    total="$(python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("total_count",0))' <<<"${cr_json}")"
    succ="$(python3 -c 'import json,sys; d=json.load(sys.stdin); print(sum(1 for r in d.get("check_runs",[]) if r.get("conclusion")=="success"))' <<<"${cr_json}")"
    inprog="$(python3 -c 'import json,sys; d=json.load(sys.stdin); print(sum(1 for r in d.get("check_runs",[]) if r.get("status")!="completed"))' <<<"${cr_json}")"
    fails="$(python3 -c 'import json,sys; d=json.load(sys.stdin); print(sum(1 for r in d.get("check_runs",[]) if r.get("status")=="completed" and r.get("conclusion") not in ("success","neutral","skipped"))) ' <<<"${cr_json}")"

    echo "ITER=${i}/${max_iters} TOTAL=${total} SUCCESS=${succ} INPROG=${inprog} FAILS=${fails}"

    # “Attached” means total>0. If none attached yet, keep waiting.
    if [ "${total}" -gt 0 ] && [ "${inprog}" -eq 0 ] && [ "${fails}" -eq 0 ]; then
      echo "DONE: checks attached and all green."
      return 0
    fi

    sleep "${interval}"
  done

  echo "STOP: checks not complete/green after bounded wait."
  return 2
}
~~~

**Perfection directive:**
If Codex notices an improvement that increases correctness, safety, clarity, or testability **within scope**, it should implement it; if unsure whether it is acceptable, STOP and ask.


Goals: G4

# AGENTS.md (Repository Agent Policy)


## Working directory (mandatory)

If you started Codex in `~/work/qsl`, first change into the **qsl-protocol repo root**:

    cd ~/work/qsl/qsl-protocol

All relative paths in directives assume you are running from the repo root above.


This file governs automated assistants (including Codex) operating on this repository.

## Mandatory reads (before any changes)
1. GOALS.md
2. PROJECT_CHARTER.md
3. DECISIONS.md
4. TRACEABILITY.md
5. [Protocol change checklist](docs/CHECKLIST_PROTOCOL_CHANGE.md) (when relevant)
6. docs/ops/IMPROVEMENT_LEDGER.md (DOC-OPS-007)

## Improvement ledger discipline (mandatory)
- Read `docs/ops/IMPROVEMENT_LEDGER.md` (DOC-OPS-007) in every lane.
- Any lane that discovers an engineering finding or a workflow/process issue, or
  advances/resolves an existing one, MUST file or update a ledger entry (with
  status, originating/last lane, and last-updated) before closeout.
- Ledger entries are class-only: no secrets, endpoints, tokens, capabilities,
  keys, plaintext, or ciphertext bodies. The ledger is subordinate to the
  governance spine and does not reorder or override `NEXT_ACTIONS.md`.

## Non-negotiable rules
- Every change MUST advance at least one Goal ID (G1–G5) and MUST NOT regress others.
- Prefer fail-closed semantics: if uncertain, abort/reject rather than accept/continue.
- No silent downgrades: any fallback must be explicit, negotiated, and documented.
- Protocol behavior changes MUST include tests/vectors in the same PR.
- Any change to state machines, key schedules, negotiation, or wire semantics MUST add a DECISIONS.md entry and update TRACEABILITY.md.
- Keep specs self-contained: do not introduce required meaning via external references.

## Required PR / task metadata
Every task/PR description MUST include:
- **Goals:** G1, G2, ... (at least one)
- **Impact:** short description of how goals are advanced
- **No-regression:** statement of invariants preserved
- **Tests/Vectors:** what was added/updated

## Goal-lint PR body requirements (exact)
- Include a standalone line in the PR body: `Goals: G1, G2, ...`
- Use ASCII commas, no ranges (e.g., avoid `G1–G5` or `G1-G5`).
- Keep the Goals line near the top so goal-lint can detect it reliably.

## If repository layout differs
If the repository does not contain the referenced files, create them at repo root.
If CI/workflow integration requires path tuning, do so without weakening enforcement intent.

## Assistant operating rules (project directive)
- All assistants and Codex sessions MUST follow docs/dev/DOC-DEV-003_Assistant_Operating_Rules_v1.0.0_DRAFT.md.
- In particular: every Codex directive must be fully contained in a code block (or split into multiple code-block directives).

## Bounded Codex operational authority
- Codex may use bounded operational authority only when the active directive explicitly opts in and names the authority tier, host/workspace or local path, exact command family, allowed mutation paths, raw-output quarantine path, redaction/publication policy, rollback/manifest requirements, stop conditions, and final response claim boundaries.
- Codex MUST NOT infer operational authority from memory, prior lanes, convenience, or the existence of `docs/ops/CODEX_BOUNDED_OPERATIONAL_AUTHORITY.md`.
- Tier 1 diagnostics and Tier 2 bounded test action require directive-specific authorization and approved test-host/workspace scope. Raw output must remain proof-root-only; repository evidence and final responses may publish safe classes only.
- Codex MUST stop before Tier 3 operator/admin action unless the active directive exactly authorizes the privileged lane. This includes sudo, systemd, firewall, Tailscale, account, shell, authorized_keys, root-owned service, backup, and other operator/admin actions.
- Codex MUST stop before Tier 4 forbidden action. This includes secret publication, destructive unbounded mutation, workflow weakening, out-of-scope protocol/crypto/security semantic changes, and public/production/security overclaims.
- Codex MUST NOT run `qwork`, `qstart`, or `qresume`.
- Codex MUST NOT publish private material and MUST NOT weaken checks, evidence gates, scope gates, public-safety, advisories, one-READY queue discipline, or claim boundaries.

## Failure-triggered investigation and safe issue resolution
- When a diagnostic, test, workflow, build, runtime check, integration path, or generated harness fails, Codex MUST inspect relevant project-owned source, tests, workflows, scripts, artifacts, logs, generated harnesses, and proof-root tooling while safe in-scope investigation remains available.
- Codex MUST NOT stop at a coarse failed, blocked, ambiguous, or insufficient label when the active directive and safety boundaries allow further source analysis, artifact review, proof-root repair, targeted diagnostics, or a narrow safe fix.
- Project-owned source analysis is authorized by default for failure classification: Codex may read relevant repository code, tests, workflows, scripts, and artifacts without a new Director turn, subject to private-material and raw-output quarantine rules.
- Safe proof-root fixes are authorized by default: Codex may fix and retry generated proof-root scripts, parsers, scanners, classifiers, manifests, fixture generators, and local harnesses when the fix stays proof-root-only and does not cross stop boundaries.
- Safe project-owned diagnostic fixes are authorized only when the active lane opts into the issue-resolution authority model. Such fixes must be minimal, stay in allowed paths, preserve redaction, preserve fail-closed behavior, preserve checks, and add tests or proof.
- Minimal project-owned bug fixes are allowed only when evidence supports the bug, the fix is narrow, the active scope allows the paths, tests/proof are added, and the fix does not alter crypto, protocol, wire, auth, state-machine, or security semantics unless the lane explicitly authorizes those semantics.
- Hard stops remain for secrets, private-material publication, privileged/root/admin actions, destructive actions, out-of-scope dependency changes, out-of-scope source paths, workflow weakening, branch-protection/settings mutation, public/security overclaims, and `qwork`/`qstart`/`qresume` execution by Codex.

## Post-fix hardening review (mandatory)
After any issue fix, the assistant MUST complete and report a post-fix hardening review before declaring the work complete. The review MUST include:
1. Correctness under stress.
2. Minimality (no unintended behavior changes).
3. Maintainability (clear, reusable, low-complexity fix shape).
4. Coverage quality (tests fail for the right reasons; no superficial pass).
5. Cross-lane stability (macOS/Linux consistency for affected areas).

## Queue successor requirement (mandatory)
For any governance close-out directive, if the current READY item is the last NA block with no successor, the directive MUST either:
1. Include an approved successor NA block to append in the same close-out, or
2. STOP before editing governance files and request explicit successor direction.

Do not invent new NAs without explicit block text provided in the directive.

## CI dependency policy for scripts/ci (mandatory)
CI shell scripts must use POSIX shell plus coreutils and `grep`/`awk`/`sed` only, unless the workflow explicitly installs additional tools.

## Documentation hygiene guardrails (mandatory)

### Doc placement rules
- Governance spine documents belong at repository root:
  `START_HERE.md`, `GOALS.md`, `AGENTS.md`, `PROJECT_CHARTER.md`, `NEXT_ACTIONS.md`, `DECISIONS.md`, `TRACEABILITY.md`.
- Canonical specs belong under `docs/canonical/**`.
- Active docs navigation belongs in `docs/INDEX.md` (single docs front door).
- Active supporting guidance and runbooks belong under `docs/**` (prefer existing folders; avoid creating new top-level doc buckets without a directive).
- Historical/superseded plans and audits belong under `docs/archive/**`, including `docs/archive/testplans/**`.
- `tests/` may contain executable tests and minimal harness docs that are directly consumed by tests; planning markdowns do not belong in `tests/` and must live in `docs/archive/testplans/**` or `docs/**`.

### Doc classification header template (for new docs)
Add this near the top of new standalone docs unless the file is a tiny subordinate README already linked from `docs/INDEX.md`:

```md
Status: Authoritative | Supporting | Archive
Owner: <team-or-role>
Last-Updated: YYYY-MM-DD
Replaces: <optional-path-or-id>
Superseded-By: <optional-path-or-id>
```

### Evidence and scan conventions (safe wording)
- In governance/docs evidence text, use short SHAs (12 hex) unless a tool explicitly requires full SHAs.
- Do not embed literal sensitive path tokens in evidence prose; use descriptive wording such as `v1-path pattern`.
- For long-hex scan references, use descriptive wording such as `hex32plus pattern`; do not paste regexes or long hex sequences.
- Leak scans primarily target runtime/test-visible output and deterministic markers; docs should still avoid unnecessary secret-like identifiers.

### Correct inventory examples
Use both commands when inventorying markdown under `tests/`:

```bash
git ls-files 'tests/*.md'
git ls-files 'tests/**/*.md'
```

Relying only on the nested pattern can miss markdown files directly under `tests/`.

### Manual docs link-integrity check (runbook)
Run this sequence after doc moves/archives and before opening a docs PR.

1) Inventory markdown files (root-level and recursive counts):

```bash
git ls-files 'tests/*.md' | wc -l
git ls-files 'tests/**/*.md' | wc -l
git ls-files 'docs/*.md' | wc -l
git ls-files 'docs/**/*.md' | wc -l
```

2) Deterministic local-link existence check (relative markdown links only):

```bash
python3 - <<'PY'
import pathlib, re

repo = pathlib.Path(".").resolve()
md_files = []
for pattern in ("*.md", "**/*.md"):
    for p in repo.glob(pattern):
        if ".git/" in p.as_posix():
            continue
        if p.is_file():
            md_files.append(p)
md_files = sorted(set(md_files))

link_re = re.compile(r'\[[^\]]+\]\(([^)#]+)(?:#[^)]+)?\)')
missing = []

for md in md_files:
    text = md.read_text(encoding="utf-8", errors="replace")
    for raw in link_re.findall(text):
        target = raw.strip()
        if not target or "://" in target or target.startswith("mailto:"):
            continue
        if target.startswith("<") and target.endswith(">"):
            target = target[1:-1]
        abs_target = (md.parent / target).resolve()
        if not abs_target.exists():
            missing.append((md.relative_to(repo).as_posix(), target))

for src, target in missing:
    print(f"MISSING_LINK {src} -> {target}")
print(f"TOTAL_MISSING {len(missing)}")
PY
```

3) Redirect index update reminder:
- If paths are moved to archive, update the relevant archive index in the same PR with old-path -> new-path mapping entries.

4) Evidence wording reminder:
- Avoid literal endpoint fragments in governance evidence text; use descriptive wording such as `v1-path pattern`.
- Use short SHAs in narrative evidence unless tooling explicitly requires full SHAs.

### Docs PR checklist (copy/paste into PR body)
Use this checklist for docs-only and docs-heavy PRs:

```md
- [ ] Scope proof included (`gh pr diff <PR#> --name-only`) and scope is docs/policy only.
- [ ] Placement rule check complete (root vs `docs/` vs `docs/archive/` vs `tests/`).
- [ ] Inventory evidence includes both root and recursive markdown patterns:
      - `git ls-files 'tests/*.md'`
      - `git ls-files 'tests/**/*.md'`
- [ ] Manual link-integrity runbook executed; reported PASS/FAIL with summary counts only.
- [ ] Redirect discipline applied for every moved/renamed doc (archive index mapping updated in same PR).
- [ ] Leak-safe evidence wording used:
      - `v1-path pattern count: <n>`
      - `hex32plus pattern count: <n>`
- [ ] No sensitive endpoints, tokens, auth headers, route tokens, or long-hex dumps pasted in PR evidence.
```

### Docs hygiene audit cadence
- Cadence: run monthly.
- Also run before major release milestones and after bulk doc move/archive PRs.

### Audit procedure (deterministic)
1) Inventory markdown counts using both root and recursive patterns:

```bash
git ls-files 'tests/*.md' | wc -l
git ls-files 'tests/**/*.md' | wc -l
git ls-files 'docs/*.md' | wc -l
git ls-files 'docs/**/*.md' | wc -l
```

2) Run the manual link-integrity runbook in this file:
- See `Manual docs link-integrity check (runbook)` and record PASS/FAIL plus summary counts.

3) If any docs were moved/renamed:
- Update the relevant archive redirect index in the same PR with old-path -> new-path mapping.

### Docs hygiene audit evidence template (copy/paste)
```md
Docs hygiene audit evidence
- Base commit: <sha12>
- tests root md count: <n>
- tests nested md count: <n>
- docs root md count: <n>
- docs nested md count: <n>
- link-check result: PASS|FAIL
- missing-link count: <n>
- redirect index updated: yes|no|n/a
- v1-path pattern count: <n>
- hex32plus pattern count: <n>
- notes: <short summary>
```

### Docs Move Protocol (Example: Move/Archive a Markdown Doc Safely)

#### Why counts can lie (common pitfall)
- `tests/**/*.md` can miss markdown files directly under `tests/`.
- Always report both counts: `tests/*.md` and `tests/**/*.md`.

#### Step-by-step protocol (copy/paste)
1) Classify the doc (`Authoritative` | `Supporting` | `Archive`) and add the header if missing.
2) Move with `git mv` (prefer move over delete when uncertain).
3) If moving to archive, update or extend the relevant redirect index in the same PR.
4) Rewrite markdown links using deterministic search/update passes (`rg` + targeted edits) without changing document meaning.
5) Run `Manual docs link-integrity check (runbook)` from this file.
6) Produce PR evidence using the template below.

#### Docs Move PR Evidence Template (copy/paste into PR body)
```md
Docs move evidence
- Scope proof command: `gh pr diff <PR#> --name-only`
- Scope proof output location: <paste concise name-only output>
- tests root md count (`tests/*.md`): <n>
- tests nested md count (`tests/**/*.md`): <n>
- docs root md count (`docs/*.md`): <n>
- docs nested md count (`docs/**/*.md`): <n>
- link-integrity runbook result: PASS|FAIL
- redirect index updated: yes|no (+ file path)
- v1-path pattern count: <n>
- hex32plus pattern count: <n>
- SHA policy: short=12 only (no full SHAs)
```

#### Quarterly spot-audit norm
- Once per quarter, reviewers should require one docs-hygiene evidence snippet on any PR that moves or renames docs.
- This is process-only enforcement; no CI/tooling changes required.
