# Automated Photo Classification

## Overview

Automated photo classification assigns a primary subject category, secondary attribute tags, and a short English description to each uploaded tree photo. It is designed for municipalities, urban forestry teams, and NGOs managing large photo collections who need to quickly surface usable whole-tree or bark views, spot visible damage or disease, and filter out blurry or off-topic uploads without manual triage.

The capability relies on an external AI vision provider rather than local GPU infrastructure. Organisations trade sending resized thumbnail images to a third-party inference API for minimal operational overhead and predictable per-photo pricing.

## Requirements and availability

Automated photo classification is available in both hosted and self-hosted deployments.

- Availability: enabled whenever an external AI vision provider key is configured; when omitted, photo uploads succeed normally and classification is skipped.
- External dependency: requires an OpenRouter account and API key, with the vision model configurable at the deployment level.

## How it works

When a user uploads a photo, the platform generates resized variants for display and storage. Once the small 480-pixel variant is ready, a background classification job sends that thumbnail to the configured vision model and records the result alongside the photo. Operators can also run bounded batch backfills to classify older untagged photos.

Each classified photo receives one primary category, a list of secondary tags, and a one-to-two sentence English description, along with the model identifier and timestamp:

- Whole tree: full tree or most of the crown and trunk visible
- Bark: close-up of trunk bark or stem surface
- Leaf: close-up of leaves, foliage, or needles
- Flower: close-up of blossoms or inflorescences
- Fruit: close-up of fruits, nuts, cones, or seeds
- Tree pit: soil, sidewalk cutout, grate, mulching, or root flare around the base
- Damage: visible injury, disease, pests, fungal fruiting bodies, broken branches, or vandalism
- Stump: cut or dead tree stump
- Irrelevant: non-tree subject, or a photo too blurry or dark to interpret
- Other: valid tree-related photo that does not fit any named category above

## Cost and effort

Using the default DeepSeek V4.1 Flash 1017 (`deepseek/deepseek-v4.1-flash-1017`) model on 480-pixel thumbnail variants incurs low per-token API pricing (about $0.075 per million input tokens and $0.30 per million output tokens on OpenRouter). No local GPU hardware or model maintenance is required, and ongoing staff effort is negligible once the provider key is configured.

## Operations and limitations

- Rate limits and retries: transient provider errors or rate limits on new uploads are retried automatically in the background; manual batch backfills process a bounded number of recent photos per run so they do not starve live uploads.
- Unconfigured environments: deployments without a provider key skip classification without raising upload errors.
- Classification accuracy: results depend on framing and lighting; when visible damage or disease is prominent, the model prioritizes damage over other categories, while ambiguous tree photos fall back to other.
- Re-classification: changing the configured model does not automatically re-process previously classified photos; operators must clear existing classification metadata on target photos before running a backfill.

## Questions organisations usually ask

### What data is sent to the external AI provider?

Only the resized 480-pixel thumbnail image is sent for analysis. Tree coordinates, contributor identities, and full-resolution original photos are not transmitted.

### What happens if we do not configure a provider key?

Uploads, resizing, and all other mapping capabilities continue to work as usual. Automated classification is simply skipped until a key is added.

### Can we classify photos uploaded before enabling this feature?

Yes. Operators can run bounded batch backfills to process older untagged photos in controlled batches.

### Can we use a different vision model?

Yes. Operators can override the default model in deployment configuration; previously classified photos retain their recorded model and tags unless cleared for re-classification.
