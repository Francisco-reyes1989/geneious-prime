<h1 align="center">Geneious Prime - Molecular Cloning & Sequence Assembly Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0969da?style=flat" alt="Release 2026"></p>

<p align="center"><i>Geneious Prime - sequence assembly, cloning simulation, primer design, plasmid mapping</i></p>

<p align="center"><img src="./assets/cover.png" alt="Geneious Prime on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Download and Install</h2>

<p align="center">
  <a href="https://francisco-reyes1989.github.io/geneious-prime/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Geneious Prime

Geneious Prime is commercial molecular biology software from Dotmatics (formerly Biomatters) for sequence alignment, de novo assembly, cloning simulation, and primer design. It combines a local sequence database with visualization tools used in research labs for plasmid maps and Sanger or NGS workflows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or higher |
| RAM | 4 GB | 16 GB for NGS assembly |
| GPU or network | Integrated graphics | Discrete GPU, network access for license server |
| Storage | 2 GB free space | SSD with 20 GB free for read datasets |
| Product-specific | Java runtime bundled with installer | Local license activation or floating license server |

## Recipes

### Recipe 1: Assemble paired-end reads into contigs
​
Build contigs from a set of Illumina paired-end FASTQ files.

1. Choose File > Import > From File and select both FASTQ files as a paired set.
2. Select the imported read documents and click Align/Assemble > De Novo Assemble.
3. Pick the assembler (Geneious, Velvet, or SPAdes), set the sensitivity, and click Start.
4. Open the resulting Contig List and review coverage and consensus per contig.

**Gotcha:** Assemblers fail silently on reads with mismatched naming conventions, so verify the mate-pair suffix before running.

### Recipe 2: Simulate a restriction cloning workflow

Plan a digest and ligation between an insert and a destination plasmid.

1. Open both the vector and insert sequences in the Sequence View.
2. Click Cloning > Copy Region to extract the insert with chosen overhangs.
3. Use Cloning > Digest with the selected enzymes on both documents.
4. Choose Cloning > Ligate and set the vector and insert fragments, then confirm the product map.

**Gotcha:** Enzymes that cut inside the insert will fragment your ligation product, so run a Check for Internal Sites first.

### Recipe 3: Design primers for a target region

Generate PCR primers around a region of interest in a template sequence.

1. Select the target region in Sequence View and click Primers > Design New Primers.
2. Set product size range, melting temperature range, and salt conditions.
3. Click OK and review candidate pairs ranked by score.
4. Save the chosen pair to the primer list and test for off-target binding with Primers > Test for Off-Target.

**Gotcha:** Primer design uses the sequence's current topology, so linearize a circular plasmid first if you need a specific amplicon across the origin.

### Recipe 4: Map a Sanger sequencing read to a reference

Align a single chromatogram against a plasmid reference to check a construct.

1. Import the .ab1 file with File > Import > From File.
2. Select the .ab1 document plus the reference sequence and click Align/Assemble > Align to Reference.
3. Run the alignment and open the resulting alignment document.
4. Inspect the chromatogram trace against the consensus in the graphical view.
​
**Gotcha:** Low-quality tail bases inflate mismatches, so trim the read ends before aligning or the variant calls become noisy.

### Recipe 5: Extract and annotate a feature from a GenBank file

Pull a coding sequence out of an annotated record and save it separately.

1. Import the .gb file and open it in Sequence View.
2. Click the feature in the annotation track to select it.
3. Choose Extract > Extract Region and tick the "Extract annotations" option.
4. Rename the new document and export it as GenBank or FASTA.

**Gotcha:** Extraction with the reverse complement option enabled will reverse the annotation strand, which can break downstream tools expecting plus-strand coordinates.

### Recipe 6: Build a phylogenetic tree from aligned sequences

Produce a tree from a multiple sequence alignment of related genes.

1. Import the sequences and run Align/Assemble > Multiple Align with your chosen algorithm.
2. Open the alignment and click Tree > Build Tree.
3. Choose a method (Neighbor-Joining, UPGMA, or MrBayes) and set the substitution model.
4. Run the tree build and export the result as Newick or Nexus.

**Gotcha:** Trees built from unaligned or gappy alignments produce misleading topologies, so trim poorly aligned ends before building.

## FAQ

### How do I transfer a license from one Windows machine to another?

Deactivate the license from the Help > License menu on the old machine, then activate it on the new one using the same license key. Floating licenses release automatically when the client closes.

### Can Geneious Prime import data from older Geneious versions?

Yes, local databases from earlier Geneious releases can be opened directly or migrated via File > Import > From Geneious Database. Back up the source database folder first.

### Does Geneious Prime run offline?

A local license allows fully offline use with your local database. Cloud storage and some BLAST database lookups require network access, so plan for connectivity if those are part of your workflow.

### Where does Geneious Prime store my local database?

By default it sits under your user profile in the Geneious folder, and the path is configurable under Preferences > General. Back up that folder before any upgrade.

## Notes

Geneious and Geneious Prime are trademarks of Dotmatics. Windows is a trademark of Microsoft Corporation. Features, menu paths, and requirements may differ between Geneious Prime releases, so check the current vendor release notes for your installed version.

<!-- m:cc480d82e1 -->
