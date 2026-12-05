# Authorities: finding, checking and citing UK law

Loaded from `uk-legal/SKILL.md`. The rule this file exists for: **an authority is delivered, not remembered.** Before a statute, provision or case appears in anything the user will rely on, look it up in the primary source and read what it says. Model memory is a lead, never a source.

## Sources

| Source | Holds | Terms | Use |
|---|---|---|---|
| [legislation.gov.uk](https://www.legislation.gov.uk) | UK, Scottish, Welsh and NI primary and secondary legislation, revised (consolidated) with amendments, point-in-time versions; UK GDPR as `eur/2016/679` | Open Government Licence v3.0 | lookup tool; free |
| [Find Case Law](https://caselaw.nationalarchives.gov.uk) (The National Archives) | judgments of the UK Supreme Court, Privy Council, Court of Appeal, High Court, and many tribunals | Open Justice Licence; bulk programmatic searching ("computational analysis") needs TNA's separate free licence | lookup tool, one judgment per citation |
| BAILII | wider historic coverage, Scottish and NI judgments | blocks automated clients | the user downloads |
| Westlaw, Lexis, Practical Law | reported versions, headnotes, citators (is it still good law?) | subscription | the user downloads or checks |

Scottish court judgments are on the Scottish Courts and Tribunals website and NI judgments on the Judiciary NI website, not on Find Case Law; treat them as manual retrievals.

## The lookup tool

```bash
UK="node skills/uk-legal/scripts/uk-sources.mjs"
$UK lookup "[2019] UKSC 32"                                   # title, date, paragraph count, opening
$UK lookup "Unfair Contract Terms Act 1977" --section 11      # extent, currency, unapplied amendments, text
$UK lookup "Working Time Regulations 1998" --regulation 4
$UK lookup "UK GDPR" --article 28
$UK lookup "Landlord and Tenant Act 1954" --section 38A --as-at 2020-01-01   # the version in force on a date
$UK fetch <matter>                                            # every authority a document cites (citation-audit)
```

The title must be exact (`Unfair Contract Terms Act 1977`, `The Working Time Regulations 1998`); the tool never takes a fuzzy hit. One lookup per authority; do not loop it over search results.

## The currency step (mandatory)

For every provision you rely on, read the lookup result before writing:

- **Extent.** `extent` is where the provision applies (`E+W`, `E+W+S`, `E+W+S+N.I.`); `extentWarning` says if it does not reach the jurisdiction of the matter (`--jurisdiction ew|s|ni`, default England and Wales).
- **Unapplied amendments.** `unappliedEffects` lists amendments made to *this provision* that legislation.gov.uk has not yet worked into the text. Read each: the published text may be out of date.
- **In force.** `currencyNote` flags prospective (not yet in force) and repealed provisions, and the date the text is valid from. A provision on the statute book is not necessarily in force.
- **Date of the matter.** For a contract signed, a dismissal made or a document written on a past date, use `--as-at` with that date.
- **Law in transition.** Where a recent Act changes the area (for example the Employment Rights Act 2025, whose provisions commence in stages, or the Data (Use and Access) Act 2025 amendments to UK GDPR and the Data Protection Act 2018), check the commencement position of the specific provision on its legislation.gov.uk page before saying what the law is, and say what you checked.

For case law, Find Case Law shows the judgment, not its later treatment. Whether a case has been overruled, doubted or distinguished needs a citator (Westlaw, Lexis) or a check of later appellate judgments: say when you have not done that.

## Jurisdictions

England and Wales is the default. Flag whenever it matters:

- **Scotland** has its own private law, courts and many separate statutes and SSIs. Some UK Acts extend to Scotland only in part (the extent field shows this).
- **Northern Ireland** has its own courts and much separate legislation (NI Orders in Council, Acts of the NI Assembly, NI Statutory Rules).
- **Wales** shares the England and Wales legal system but has devolved legislation (Senedd Acts, Welsh SIs) in devolved areas such as housing.

When the matter touches Scotland or Northern Ireland, say the advice is limited to England and Wales and that local advice is needed.

## Citing

- House style for UK legal writing is OSCOLA. Neutral citations first: `Tillman v Egon Zehnder Ltd [2019] UKSC 32`, pinpointed to the paragraph `at [87]`; add a law-report citation where the user has one.
- Legislation: `Unfair Contract Terms Act 1977, s 11(1)`; `Working Time Regulations 1998, reg 4`; `UK GDPR, art 28(3)`.
- Quote exactly, in single quotation marks, with omissions marked `…` and insertions in `[square brackets]`. These forms are what `citation-audit` extracts and checks.
- A citation you could not deliver from a primary source is marked as unverified in the text, never presented as checked.

## Before anything goes out

Run `citation-audit` (profile `uk`, sources from `uk-sources.mjs fetch`) over any document with citations that a person will sign, file or send.
