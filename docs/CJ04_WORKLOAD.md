# CJ04 Administrative review workload

The simulation supplies tasks for voluntarily submitted reports. Each task has an explicit administrative work and travel cost in minutes. Authorized, qualified reviewers have a finite per-period budget. Tasks that exceed the remaining budget stay pending and can be reviewed in a later period.

A review records whether an attached statement is available for independent review. It makes no finding about the statement's truth or a person's guilt. Access follows the case register's reviewer permissions.

The event history supports deterministic replay. The matched matrix covers work and travel costs and reports with and without statements. Tests also check capacity exhaustion, qualification and deferred completion.

This layer does not implement field investigation, incident discovery, adjudication or sanctions. Travel costs and reviewer qualifications are supplied by the simulation.
