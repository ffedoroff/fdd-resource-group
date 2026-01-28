# FDD Commands Renaming Plan

Based on FDD workflow phases and execution order from:
- `FDD/workflows/README.md` - Workflow categories and phases
- `FDD/README.md` - 6-layer flow (Layer 0-5)
- `FDD/QUICKSTART.md` - Quick start sequence

## Proposed Numbering

### 00. General/Help
- `fdd.md` → `fdd00.md` (General FDD help/skill reference)

### Phase 0: Adapter Setup (Layer 0)
- `fdd-adapter.md` → `fdd01-adapter.md` (Main adapter creation/update)
- `fdd-adapter-bootstrap.md` → `fdd02-adapter-bootstrap.md` (Quick bootstrap)
- `fdd-adapter-manual.md` → `fdd03-adapter-manual.md` (Manual setup)
- `fdd-adapter-auto.md` → `fdd04-adapter-auto.md` (Auto-detect from codebase)
- `fdd-adapter-agents.md` → `fdd05-adapter-agents.md` (AI agent integration)
- `fdd-adapter-validate.md` → `fdd06-adapter-validate.md` (Adapter validation)

### Phase 1: PRD & Architecture Design (Layer 1-2)
- `fdd-prd.md` → `fdd07-prd.md` (Create/update PRD)
- `fdd-prd-validate.md` → `fdd08-prd-validate.md` (PRD validation)
- `fdd-design.md` → `fdd09-design.md` (Create/update overall design)
- `fdd-design-validate.md` → `fdd10-design-validate.md` (Design validation)
- `fdd-adr.md` → `fdd11-adr.md` (Create/update ADRs)
- `fdd-adr-validate.md` → `fdd12-adr-validate.md` (ADR validation)

### Phase 2: Feature Planning (Layer 3-4)
- `fdd-features.md` → `fdd13-features.md` (Create/update features manifest)
- `fdd-features-validate.md` → `fdd14-features-validate.md` (Features manifest validation)
- `fdd-feature.md` → `fdd15-feature.md` (Create/update feature design)
- `fdd-feature-validate.md` → `fdd16-feature-validate.md` (Feature design validation)

### Phase 3: Feature Implementation (Layer 5)
- `fdd-code.md` → `fdd17-code.md` (Implement feature from design)
- `fdd-code-validate.md` → `fdd18-code-validate.md` (Code validation)

## Summary

Total: 19 commands
- 00: General (1)
- 01-06: Adapter setup (6)
- 07-12: PRD & Architecture (6)
- 13-16: Feature planning (4)
- 17-18: Implementation (2)

## Rationale

1. **fdd00.md** - General reference, should be first
2. **fdd01-06** - Adapter setup is foundational (Phase 0)
3. **fdd07-12** - PRD and Design come before features (Phase 1)
4. **fdd13-16** - Feature planning before implementation (Phase 2)
5. **fdd17-18** - Implementation is final step (Phase 3)

Within each phase, operation workflows (create/update) come before validation workflows, matching the natural execution flow.
