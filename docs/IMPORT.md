# Warranty evidence import

The integration reads file exports shaped around Oracle Fusion Cloud SCM. The starter runs against `fixtures/case.tsv`. An adapter can add the JSON reads below without changing the decision input. Use one folder per export cut and keep the original pages beside the normalised rows.

## Read contracts

All three resources use GET under `/fscmRestApi/resources/11.13.18.05`. The offline reader should accept an explicit page list per collection and check `offset`, `count`, `items` and `hasMore`. The first page starts at offset zero and the following page must start after the last row read. A missing page, inconsistent count or repeated ID with changed payload blocks use of the export. Keep numeric IDs as exact strings inside the normalised model.

| Collection | Read and match | Decision evidence |
| --- | --- | --- |
| `installedBaseAssets` | `AssetId` identifies the machine. `SerialNumber` can help verify the workshop crosswalk. | Machine identity and the units being serviced. |
| `assetWarrantyContracts` | Read by asset ID using the `ContractsByAssetId` finder. Retain `ContractId` for each decision. | The contract and covered asset must be reviewed together. Map approved dates and part and labour terms to explicit coverage rules. |
| `assetWarrantyClaims` | Deduplicate by `ClaimId`. Retain `ClaimNumber`, `AssetId` and `WorkOrderNumber` as evidence. | Join to the workshop repair or failure record to establish the incident date and part serial. |

[Asset collection](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/26c/fasrp/op-installedbaseassets-get.html) · [Contract collection](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/26c/fasrp/op-assetwarrantycontracts-get.html) · [Claim collection](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/25d/fasrp/op-assetwarrantyclaims-get.html)

The local workshop export must provide a stable repair ID, asset ID, fitment position, part serial, installation date and any replacement coverage term. The incident export must include the failure date. A filing date describes when a claim was lodged. Translate verified date-only values into day indices from one declared epoch for the fixture. Record the matching file and record IDs beside every emitted row.

## Test the adapter offline

`oracle-sample.json` demonstrates the asset page envelope and links source asset 101 to the synthetic serial ASSET-A. Add separate contract, claim and workshop fixtures that produce the normalised TSV, then compare the decision with `expected.txt`. The part installed on day 70 has 90 days' cover, so coverage includes day 159 and expires from day 160. Two different fitments with the same effective day require review when there is no timestamp or other reliable ordering. Provide a missing final page, a reused claim ID and an unknown serial to exercise these paths before exposing any submission operation.
