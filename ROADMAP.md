# Warranty Claims Lab roadmap

The service adviser can already check a machine warranty in an asset system. This project reconstructs which part was installed when the failure happened and applies the cover that follows that part. The difficult cases arise when the repair history, claims and cover terms arrive from different systems or are revised later.

Plan for about 12 hours after the starter. Allow 3 hours each for import, coverage and persistence, then 3 hours for the review and export.

1. Import the three source collections from offline JSON fixtures with explicit page and identity validation, then link workshop repairs to the original and replacement assets. Treat two incompatible installs in one slot at the same time as a review exception.
2. Model parts and labour independently, with coverage terms, exclusions, payer and overlapping contracts. Check the first and last eligible day against hand-worked cases.
3. Save claims durably. Replaying one source claim must preserve its original decision and conflicting re-use must be rejected. Test changes to a repair history after a claim was reviewed.
4. Show the service adviser the installation and contract evidence behind each decision. Export a claim draft and unresolved evidence list.
