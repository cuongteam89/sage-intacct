<h1 align="center">Sage Intacct - Cloud Financial Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0969da?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Sage Intacct - cloud accounting, automated billing, financial reporting, book close</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sage Intacct on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🛠️ Install Now</h2>

<p align="center">
  <a href="https://cuongteam89.github.io/sage-intacct/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Sage Intacct

Sage Intacct is a cloud-based financial management and accounting platform from Sage Group, built for finance teams that need automated billing, faster period close, and real-time reporting. It runs in a browser on Windows desktops alongside connected services such as bank feeds and CRM sync.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit, current build) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or better |
| RAM | 4 GB | 8 GB or more |
| Network | 10 Mbps broadband | 25 Mbps or better, wired preferred |
| Storage | 2 GB free for browser cache and exports | 10 GB free SSD |
| Browser | Current Chrome or Edge | Latest Edge with hardware acceleration on |

## Recipes

### Recipe 1: Create and submit a customer invoice
​
Generate an invoice from a sales order and post it to the ledger.

1. Open **Accounts Receivable > Invoices** and click **Add**.
2. Choose the customer, set the invoice date and due date, then add line items with the correct GL account.
3. Click **Save**, then **Submit** to place the invoice in the approval queue.

**Gotcha:** An invoice stays in Draft and posts nothing until submitted, so a saved-only invoice will not appear in aging reports.

### Recipe 2: Import a batch of journal entries from CSV

Load a period adjustment batch without typing each line by hand.

1. Go to **General Ledger > Journal Entries** and click **Import**.
2. Download the CSV template so column headers and account IDs match your chart of accounts exactly.
3. Map the file columns, preview the validation results, and click **Import**.
4. Open the created entry, review debits and credits, then click **Post**.

**Gotcha:** Account IDs must match exactly, including leading zeros, or the whole row is rejected and the batch stays unposted.

### Recipe 3: Reconcile a bank account

Match imported bank transactions against recorded cash entries.

1. Open **Cash Management > Reconcile** and select the bank account and statement period.
2. Import the bank statement file (OFX, QFX, or CSV) and let the system suggest matches.
3. Accept suggested matches, resolve unmatched items, then click **Reconcile** to close the statement.

**Gotcha:** Transactions dated outside the statement period are excluded from the reconciliation window and must be handled in the next cycle.

### Recipe 4: Set up a recurring billing schedule

Automate a monthly subscription charge for a customer contract.

1. Go to **Order Entry > Recurring Transactions** and click **Add**.
2. Select the customer, set the frequency to Monthly, and enter the start and end dates.
3. Add the billing lines and template, then save and activate the schedule.

**Gotcha:** If the contract end date is missing, the schedule keeps generating invoices indefinitely, so always set a stop date.
​
### Recipe 5: Run a period close checklist

Lock the current period with a repeatable close sequence.

1. Open **General Ledger > Close Checklist** and select the period.
2. Work each task in order: post accruals, run depreciation, reconcile subledgers.
3. Review the trial balance, then click **Close Period** to lock entries.

**Gotcha:** Closing a period does not block new entries dated in it unless the book is set to restrict posting to closed periods.

### Recipe 6: Build a real-time financial dashboard

Assemble a live report for a management review.

1. Go to **Reports > Financial Reports** and click **New**.
2. Pick a report type (balance sheet, income statement, or custom), then drag accounts onto the layout.
3. Set filters for period, department, and location, then click **Run**.
4. Click **Save As** and share the report with the finance team.
​
**Gotcha:** Report results depend on posted entries only, so unposted journal entries will not appear until they are posted.

## FAQ

### How does Sage Intacct handle multi-entity consolidations?

Each entity has its own books, and the consolidation module rolls them into a parent with currency translation and elimination entries configured once.

### Can I connect Sage Intacct to my bank for automatic feeds?

Yes, bank feed connections are set up under Cash Management and pull transactions daily, which then flow into the reconciliation screen.

### What file formats work for importing transactions?

CSV is the standard for journal entries and invoices; bank statements accept OFX, QFX, and CSV depending on the institution.

### Does Sage Intacct support role-based permissions?

Yes, user roles and permissions are assigned under Company > Users, and access can be scoped by module, entity, and report.

## Notes

Sage Intacct is a registered trademark of Sage Group plc. This page describes the product for Windows users and is not affiliated with or endorsed by Sage. Feature names, menus, and file formats follow the vendor's documentation and may change between releases.

<!-- m:7da44a705a -->
