#!/usr/bin/env python3
"""Validation test for decision-layer.ttl (ADR-048/ADR-049) with EL-profile guard.

Asserts:
  1. The TTL parses cleanly with rdflib.
  2. Required classes / properties are declared with the right types and causal
     evidence is not declared transitive.
  3. Version 3: the dl: term inventory is exactly the decision-record terms plus
     dl:reason and dl:writer; assertion-version and closure terms are not
     defined here (they are temporal: terms of the Agent Memory Ontology, which
     is referenced by IRI only); every IRI belongs to an allowed namespace.
  4. decision-layer.ofn agrees with the TTL on declarations, domains, ranges
     and version (the OFN is parsed with a small reader; no OWL API needed).
  5. EL-SAFETY GUARD (ADR-047 §3a): the graph contains NO triple asserting
     owl:inverseOf, owl:FunctionalProperty, or owl:InverseFunctionalProperty.

Exit code 0 = all pass, 1 = failure.
"""
import re
import sys
from pathlib import Path

from rdflib import Graph, RDF, OWL, RDFS, XSD, URIRef
from rdflib.namespace import Namespace

TTL = Path(__file__).with_name("decision-layer.ttl")
OFN = Path(__file__).with_name("decision-layer.ofn")
DL = Namespace("https://narrativegoldmine.com/ns/dl#")
PROV = Namespace("http://www.w3.org/ns/prov#")
TEMPORAL = Namespace("https://w3id.org/agent-memory/temporal#")

g = Graph()
g.parse(TTL, format="turtle")
print(f"[ok] parsed {TTL.name}: {len(g)} triples")

failures = []


def check(cond, msg):
    print(f"{'[ok]  ' if cond else '[FAIL]'} {msg}")
    if not cond:
        failures.append(msg)


# --- structural expectations -------------------------------------------------
check((DL.DecisionRecord, RDF.type, OWL.Class) in g,
      "dl:DecisionRecord is an owl:Class")
check((DL.DecisionRecord, RDFS.subClassOf, PROV.Activity) in g,
      "dl:DecisionRecord rdfs:subClassOf prov:Activity")

for p in (DL.caused, DL.precedentFor, DL.influenced, DL.consideredInput, DL.governedBy):
    check((p, RDF.type, OWL.ObjectProperty) in g, f"{p.split('#')[1]} is an owl:ObjectProperty")

for p in (DL.caused, DL.precedentFor):
    check((p, RDF.type, OWL.TransitiveProperty) not in g,
          f"{p.split('#')[1]} remains direct evidence, not transitive")

for p in (DL.validFrom, DL.validTo):
    check((p, RDF.type, OWL.DatatypeProperty) in g, f"{p.split('#')[1]} is an owl:DatatypeProperty")

for p in (DL.validFrom, DL.validTo):
    check((p, RDFS.range, XSD.dateTime) in g, f"{p.split('#')[1]} range is xsd:dateTime")

# --- version 3: dl: inventory and namespaces -------------------------------
DL_TERMS = {"DecisionRecord", "caused", "precedentFor", "influenced", "consideredInput",
            "governedBy", "validFrom", "validTo", "reason", "writer"}
ttl_dl_terms = {str(s_)[len(str(DL)):] for s_ in set(g.subjects())
                if isinstance(s_, URIRef) and str(s_).startswith(str(DL))}
check(ttl_dl_terms == DL_TERMS, f"TTL defines exactly the v3 dl: terms (diff: {sorted(ttl_dl_terms ^ DL_TERMS)})")
for p in (DL.reason, DL.writer):
    check((p, RDF.type, OWL.DatatypeProperty) in g, f"{p.split('#')[1]} is an owl:DatatypeProperty")
check((DL.reason, RDFS.domain, TEMPORAL.Closure) in g or not list(g.triples((DL.reason, RDFS.domain, None))),
      "dl:reason has no domain or temporal:Closure")
check((DL.reason, RDFS.range, XSD.string) in g, "dl:reason range is xsd:string")
check((DL.writer, RDFS.domain, PROV.Activity) in g, "dl:writer domain is prov:Activity")
for p in (DL.validFrom, DL.validTo):
    check(not list(g.triples((p, RDFS.domain, None))), f"{p.split('#')[1]} carries no rdfs:domain")
    check((p, OWL.deprecated, None) in g, f"{p.split('#')[1]} is marked owl:deprecated")
ALLOWED_NS = tuple(str(n) for n in (DL, PROV, OWL, RDFS, RDF, XSD, TEMPORAL))
used = {str(t) for triple in g for t in triple if isinstance(t, URIRef)}
stray = sorted(u for u in used if not u.startswith(ALLOWED_NS) and not u.startswith("https://narrativegoldmine.com/ns/dl")
               and not u.startswith("https://creativecommons.org/") and not u.startswith("https://w3id.org/agent-memory/"))
check(not stray, f"every IRI is in an allowed namespace (stray: {stray})")
check(not list(g.triples((TEMPORAL.Closure, None, None))) and not any(
          str(s_).startswith(str(TEMPORAL)) for s_ in g.subjects()),
      "temporal: terms are referenced, never defined here")
check((URIRef("https://narrativegoldmine.com/ns/dl"), OWL.versionIRI, URIRef("https://narrativegoldmine.com/ns/dl/3")) in g,
      "owl:versionIRI is dl/3")
ver = g.value(URIRef("https://narrativegoldmine.com/ns/dl"), OWL.versionInfo)
check(ver is not None and str(ver) == "3", "owl:versionInfo is 3")

# --- TTL / OFN parity --------------------------------------------------------
ofn = OFN.read_text()
ns = {"dl": str(DL), "prov": str(PROV), "temporal": str(TEMPORAL),
      "xsd": str(XSD), "rdfs": str(RDFS), "owl": str(OWL)}


def expand(curie):
    pre, local = curie.split(":", 1)
    return URIRef(ns[pre] + local)


decl = {(kind, expand(c)) for kind, c in
        re.findall(r"Declaration\((Class|ObjectProperty|DataProperty)\(([\w]+:\w+)\)\)", ofn)}
ofn_dom = {(expand(a), expand(b)) for a, b in
           re.findall(r"(?:Object|Data)PropertyDomain\((\w+:\w+) (\w+:\w+)\)", ofn)}
ofn_rng = {(expand(a), expand(b)) for a, b in
           re.findall(r"(?:Object|Data)PropertyRange\((\w+:\w+) (\w+:\w+)\)", ofn)}
ttl_dom = {(s_, o) for s_, _, o in g.triples((None, RDFS.domain, None))}
ttl_rng = {(s_, o) for s_, _, o in g.triples((None, RDFS.range, None))}
check(ofn_dom == ttl_dom, f"OFN domains equal TTL domains (diff: {sorted(ofn_dom ^ ttl_dom)})")
check(ofn_rng == ttl_rng, f"OFN ranges equal TTL ranges (diff: {sorted(ofn_rng ^ ttl_rng)})")
kinds = {"Class": OWL.Class, "ObjectProperty": OWL.ObjectProperty, "DataProperty": OWL.DatatypeProperty}
dl_ttl = {(k, s_) for k, t in kinds.items() for s_ in g.subjects(RDF.type, t)
          if str(s_).startswith(str(DL))}
dl_ofn = {(k, c) for k, c in decl if str(c).startswith(str(DL))}
check(dl_ttl == dl_ofn, f"OFN declares every dl: term the TTL does (diff: {sorted(dl_ttl ^ dl_ofn)})")
check('Annotation(owl:versionInfo "3")' in ofn, "OFN carries owl:versionInfo 3")
check("<https://narrativegoldmine.com/ns/dl/3>" in ofn, "OFN carries versionIRI dl/3")
ofn_prefixes = set(re.findall(r"Prefix\((\w+):=<([^>]+)>\)", ofn))
check({u for _, u in ofn_prefixes} <= set(ALLOWED_NS), f"OFN prefixes are all allowed namespaces ({sorted(ofn_prefixes)})")
ofn_dl = {str(expand(c))[len(str(DL)):] for c in set(re.findall(r"\bdl:\w+", ofn))}
check(ofn_dl == DL_TERMS, f"OFN mentions exactly the v3 dl: terms (diff: {sorted(ofn_dl ^ DL_TERMS)})")

# --- EL-PROFILE GUARD (ADR-047 §3a) -----------------------------------------
forbidden_predicates = [OWL.inverseOf]
forbidden_types = [OWL.FunctionalProperty, OWL.InverseFunctionalProperty]

for pred in forbidden_predicates:
    hits = list(g.triples((None, pred, None)))
    check(not hits, f"EL-GUARD: no triple uses predicate {pred} ({len(hits)} found)")

for typ in forbidden_types:
    hits = list(g.triples((None, RDF.type, typ)))
    check(not hits, f"EL-GUARD: no resource typed {typ} ({len(hits)} found)")

# also catch the forbidden classes appearing as object of ANY predicate
for typ in forbidden_types + [OWL.inverseOf]:
    obj_hits = [t for t in g.triples((None, None, typ))]
    check(not obj_hits, f"EL-GUARD: {typ} never appears as an object ({len(obj_hits)} found)")

print()
if failures:
    print(f"RESULT: FAIL ({len(failures)} check(s) failed)")
    sys.exit(1)
print("RESULT: PASS — parses and stays within OWL 2 EL (no inverse/functional/inverse-functional)")
sys.exit(0)
