---
id: ADR-2229
title: The dl vocabulary retires its own closure terms for upstream temporal terms
date: 2026-12-04
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 2496889c00ec939f8c70f82e509304b38972f638
verified_paths: [ontology/decision-layer.ttl, ontology/decision-layer.ofn, ontology/test_decision_layer.py, NOTICE]
owner: jjohare
review_trigger: a new memory-ontology release that renames or removes a temporal term named here, or a loader that reads ontology/decision-layer.ttl at runtime
repo: agentbox
evidence_class: source+test
acceptance_boundary: ontology/test_decision_layer.py parses the TTL with rdflib and checks the OFN against it by a small reader; neither file was loaded by an OWL reasoner. A sample version and closure carrying dl:reason conformed to the v0.4.0 temporal shapes under Jena 6.3.0 (not committed). No runtime consumer reads either file. Staged until VisionClaw writes the estate-temporal-v3 binding.
guard: [ontology/test_decision_layer.py]
---

# ADR-2229 — The dl vocabulary retires its own closure terms for upstream temporal terms

## Context
ADR-2220 gave version 2 of the `dl:` vocabulary its own closure terms because the Agent Memory Ontology had none. Upstream v0.4.0 (eljeffeg/memory-ontology, CC BY 4.0, namespace `https://w3id.org/agent-memory/temporal#`) now defines `temporal:TemporalAssertion`, `temporal:Closure`, `temporal:supersedes` and `temporal:closes`, and its shapes accept classic rdf:subject/predicate/object reification. Keeping parallel terms would leave two spellings of one rule.

## Decision
`ontology/decision-layer.ttl` and `.ofn` go to version 3 (`owl:versionIRI` `dl/3`, `owl:versionInfo "3"`):
- `dl:Closure`, `dl:closesVersion`, `dl:closes` and `dl:validUntil` are removed outright, not deprecated, together with every `http://nova.dev/` IRI and the `memory:Clock` declaration.
- Versions and closures use `temporal:TemporalAssertion`, `temporal:Closure`, `temporal:validFrom`, `temporal:recordedFrom`, `temporal:supersedes`, `temporal:closes`, `temporal:ValidTime` and `temporal:RecordedTime`. They are named in the header comment and not defined here.
- Kept: the decision-record terms, `dl:writer`, and `dl:reason`, which may annotate a `temporal:Closure` (upstream has no reason term; its closure shape is not closed). `dl:reason` loses its domain, because the class is upstream's.
- `dl:validFrom` and `dl:validTo` stay deprecated, without a domain, and mean only the in-force interval of a decision record (ADR-049). Their comments no longer cite the retired terms.
- The test pins the exact `dl:` term inventory and an allow-list of namespaces for the TTL and the OFN, so a retired term or old namespace cannot return silently.
- NOTICE credits the w3id temporal namespace, release v0.4.0 and the terms named.
- This amends ADR-2220, whose version-2 closure terms are retired here. Its Amendment section records the pointer.

## Consequences
- Data written with the version-2 closure terms or the nova.dev IRIs no longer matches this vocabulary. Nothing in this repository writes it.
- `docs/PROTOCOL-registry.md` and `tests/contract/linked-data/uris-temporal-v2-golden.contract.spec.js` pin ids hashed from payload keys (`validUntil` is a JSON key of the hash input, not an IRI) and plain strings, so they do not depend on these IRIs. Whether VisionClaw changes the payload is its decision and is recorded there.
- A reasoner loading only this file sees `temporal:Closure` as undeclared.

## Verification
At the verified commit's successor: `python3 ontology/test_decision_layer.py` passes; both files parse (rdflib for the TTL, the test's reader for the OFN). Jena `shacl validate` with the v0.4.0 temporal shapes reported `sh:conforms true` for a classic-reified version and a closure carrying `dl:reason`.
