# Voice Notes

## Overview

Voice notes let a field user record a spoken note about a tree and have it turned into structured record changes without typing on a phone. The user holds a button on the tree page, speaks for up to a minute, and releases. The platform transcribes the audio and interprets it in the same request, then applies the changes it recognised. The user is told whether the note was understood, so they know whether to check the record or try again.

The capability trades three things for that convenience: audio is processed by a third-party provider, each request stays open for several seconds while transcription and interpretation run, and recognised edits are applied automatically without a confirmation step. Organisations that accept those trade-offs get faster field data entry and fewer transcription mistakes than manual typing on a small screen.

## Requirements and availability

Voice notes are available in both hosted and self-hosted deployments when the deployment is configured with an OpenRouter key. Without a key, recordings cannot be processed and fail with an error; tree editing continues to work as before.

- Browser: a microphone and a secure browser context. The browser recording interfaces are exposed only on secure origins and only after the user grants microphone permission.
- Role: an authenticated user with tree edit permission. A comment is only written when the user's role also allows commenting.
- Infrastructure: an OpenRouter account and key. This MVP does not require object storage or a message broker; audio is processed in memory during the request.
- Model: the default transcription model is Google Gemini 3.5 Transcribe, served by Google AI Studio. It is not available through OpenRouter's EU in-region routing, so EU-only operators should select a different transcription model. Both the transcription model and the interpretation model are deployment-configurable.

Deployment settings for the provider key and models are listed in the [configuration reference](../../Configuration.md).

## How it works

Hold the voice button on a tree page and speak; recording stops when the button is released or after 60 seconds, whichever comes first. Releasing sends the audio immediately. There is no separate save step.

The platform first transcribes the audio. It handles English, Russian, and Armenian and detects the spoken language automatically, so the user does not choose one. A second model then reads the transcript and extracts structured changes. The supported changes are tree height, trunk girth (circumference), crown diameter, species, tree state, a free-text comment, and observation flags such as bark damage or a v-fork.

The response reports whether anything was understood. On success the tree page reloads with the applied values and the user sees a confirmation. When nothing usable was recognised, the user is shown the transcript with a warning instead, and the record is left unchanged.

The transcript is kept with the recording for audit. The audio itself is not stored. Observations are merged with the tree's existing flags rather than replacing them, so a new note cannot silently clear an earlier defect report. A species change is made only when the spoken name matches an entry in the species catalogue exactly, ignoring case; otherwise the name is added as a comment for a person to review.

## Cost and effort

Both provider calls are billed per token. The default transcription model charges per input and output token; a 60-second clip is roughly 1,920 input tokens at about 32 tokens per second, plus the tokens in the returned transcript. The interpretation model is a chat model billed per input and output token for the transcript, the tree context, and the returned actions.

Costs are recorded per instance against each recording, including when the changes fail to apply, so spend is visible even for unsuccessful notes. Pricing changes over time and depends on the selected models; confirm current rates with the provider. No local GPU or model hosting is required, and staff effort after configuration is limited to reviewing unclear notes and monitoring cost.

## Operations and limitations

- Duration: a note is limited to 60 seconds. Longer observations should be split or entered as a comment.
- Languages: English, Russian, and Armenian are supported. Other languages may transcribe poorly.
- Latency: requests are synchronous and typically take several seconds. The control shows a spinner while it waits, and a very slow response ends in an error that can be retried.
- Accuracy: background noise, unclear units, and accented speech can produce wrong or empty transcripts. Measurements outside plausible ranges, such as a height below half a metre, are dropped and reported in the warnings instead of being written.
- Wrong tree: a note applies to the tree whose page it was recorded on. There is no confirmation step, so recording against the wrong tree writes to that tree.
- Safety: voice notes cannot delete, replace, or move a tree, and cannot change coordinates. The only effects are the field updates, comments, and observation flags described above.
- Auditing: every recording stores its transcript, user, instance, and timestamp. Administrators can trace a change back to the note that produced it.
- Failure handling: unexpected provider, parsing, or database failures produce Sentry events carrying the instance name, user name, and transcript where available. Notes that were simply not understood produce warnings rather than errors. Expected rejections, such as an empty recording or insufficient permission, are returned to the user without alerting.
- Retention: transcripts are retained; audio is not.

## Questions organisations usually ask

### What audio is sent to the provider?

The complete recording, up to 60 seconds, is sent to OpenRouter and forwarded to the selected model for transcription. It is processed in memory and is not written to object storage. The platform keeps the returned transcript and the resulting changes.

### What happens if we do not configure a provider key?

Voice notes cannot be processed and attempts fail with an error. All other tree editing, including manual entry and photo classification, continues to work when its own configuration is present.

### How can we audit changes made by voice?

Each recording retains the transcript, the user, the instance, and the time, and the tree record keeps its normal change history. An administrator can compare the transcript with the applied values to see what was recognised. Nothing bypasses the standard editing record.

### Is there a confirmation step before changes are applied?

No. Accepted changes are applied automatically and the user is told afterwards whether the note was understood. This is a deliberate trade-off for speed in the field. Organisations that need review can restrict tree edit permission to trusted roles or ask staff to verify records after a session.

### How long can a request take?

Typically a few seconds for a 60-second note, because transcription and interpretation run one after the other in the same request. The interface waits with a spinner and times out rather than leaving the control stuck.

### Can we use different models?

Yes. Both the transcription model and the interpretation model are deployment settings. EU-only deployments should choose a transcription model available through EU in-region routing, since the default is not. See the [configuration reference](../../Configuration.md) for the available settings.
