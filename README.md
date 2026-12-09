# Warranty Claims Lab

An offline Rust starter for checking whether a replacement part is covered after the machine warranty expires. The CLI reads one normalised file, finds the last recorded compressor installation as of failure and explains the result. Labour goes to review in this fixture. All fixtures are synthetic.

```sh
cargo test --offline --locked
cargo run --offline --locked -- fixtures/case.tsv
```

`case.tsv` has three record shapes. Fields are separated by tabs. Dates are whole days on the fixture timeline and end days are exclusive.

| Record | Fields after the record type |
| --- | --- |
| asset | asset ID, machine warranty end day |
| install | repair ID, asset ID, replacement serial, installed day, parts cover in days |
| claim | claim reference, asset ID, claimed serial, failure day |

The linked Oracle Fusion resources for a later importer are `installedBaseAssets`, `assetWarrantyContracts` and `assetWarrantyClaims` under `/fscmRestApi/resources/11.13.18.05`. Use asset ID and serial for the joins, and collect workshop repair history separately. The abbreviated JSON sample is an illustration for the installed assets adapter. The CLI runs from the TSV. [Assets](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/26c/fasrp/op-installedbaseassets-get.html) · [Coverage](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/26c/fasrp/op-assetwarrantycontracts-get.html) · [Claims](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/25d/fasrp/op-assetwarrantyclaims-get.html)

[Offline import contract](docs/IMPORT.md) · [Roadmap](ROADMAP.md) · [MIT licence](LICENSE)
