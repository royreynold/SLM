# Fix Exception Policy

Work outside TODO may proceed only for:

- A confirmed security vulnerability
- A reproducible bug
- Broken compilation
- Existing failing tests caused by a defect
- A production incident
- Data corruption or integrity defects
- A confirmed regression
- An immediate reliability or availability issue

Not permitted:

- New features disguised as fixes
- Cosmetic work
- Unrequested optimization
- Architectural redesign
- Dependency upgrades unrelated to the fix
- Scope expansion beyond the confirmed defect

Required fields:

```text
FIX-ID:
CATEGORY:
SEVERITY:
ROOT CAUSE:
EVIDENCE:
AFFECTED FILES:
MINIMUM REQUIRED CHANGE:
TESTS PERFORMED:
SECURITY IMPACT:
FOLLOW-UP REQUIRED:
```

Substantial follow-up must become a proposed TODO entry; it must not be implemented under the exception.

