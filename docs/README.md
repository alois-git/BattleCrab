# Documentation

BattleCrab is an Interlude server based on aCis and checked against the official C4
server. When a document and the code disagree, the code is right.

| Document | What it answers |
|---|---|
| [RUNNING.md](RUNNING.md) | How to run the servers and the test bot on your own computer. |
| [GAME_RULES.md](GAME_RULES.md) | Which source decides a rule, what differs from the sources, and what this server does not have. |
| [PROJECT_LAYOUT.md](PROJECT_LAYOUT.md) | Where code lives, where new code goes, and the main design decisions. |
| [THREADING_MODEL.md](THREADING_MODEL.md) | Which thread does what, and why one thread owns the world. |
| [PROTOCOL.md](PROTOCOL.md) | The Interlude protocol, revision 746: connection, encryption, opcodes, system messages. |
| [DATABASE.md](DATABASE.md) | Creating a database, adding a migration, generating the entities, PostgreSQL. |
| [LOGGING.md](LOGGING.md) | Log files, audit records and metrics, and how to search them. |
| [MONITORING.md](MONITORING.md) | Live metrics, log search and the client list in the dashboard. |
| [SECURITY.md](SECURITY.md) | Protection against floods and abuse. |
| [DASHBOARD.md](DASHBOARD.md) | Design of the web dashboard and its API. |

Documents about finished work, such as the porting plans and the reviews, are only in the
git history: `git log --diff-filter=D --name-only -- docs`.
