# Video Production Studio

Shared domain language for programmatic video production across the rendering engine, studio capabilities, channels, and individual episodes.

## Language

### Architecture Layers

**Engine**:
The brand-neutral video rendering runtime that turns pure frame logic and audio mixes into video output.
_Avoid_: Framework, pipeline

**Studio**:
The brand-neutral production layer built on the **Engine** that provides reusable **Craft Primitives**, **Domain Tools**, editorial compilation, and quality-control workflows shared across all **Brands** and **Episodes**.
_Avoid_: Template engine, brand kit

**Craft Primitive**:
A reusable, aesthetically neutral building block in the **Studio** (such as camera math, shaders, typography layout, audio processing, or transitions) that carries no **Brand**-specific palette or style.
_Avoid_: Template widget, brand component

**Domain Tool**:
A subject-matter capability in the **Studio** (such as cartographic map baking or video telemetry analysis) usable by any **Episode** regardless of **Brand**.
_Avoid_: Brand tool, brand script

### Identity & Episodes

**Brand**:
A governed channel identity combining machine-enforced delivery guardrails, a **Directing Guide**, a **Visual Ledger**, and an optional **Show Package** without absorbing single-**Episode** story assets.
_Avoid_: Brand profile, style preset

**Show Package**:
A reusable, modular visual library owned by a **Brand** (typography treatments, subtitles, callouts, data graphics, and recurring visual stages) that gives a channel instant on-air recognition across **Episodes** without locking single-**Episode** storytelling.
_Avoid_: Brand signature, scene template, episode prop

**Directing Guide**:
A **Brand**'s creative and editorial playbook describing its audience, voice, visual worlds, narrative rhythm, and anti-slop boundaries for authors and agents.
_Avoid_: Playbook JSON, style bible

**Episode**:
A standalone video production driven by its own subject matter and **Episode Blueprint**, optionally combining one **Brand**'s guardrails and **Show Package** with topic-specific art and one-off props.
_Avoid_: Instance, render job

**Episode Blueprint**:
The pre-production creative specification for a single **Episode**, defining its topic-driven art direction, color script, styleframes, motion language, and act-and-beat structure.
_Avoid_: Brand spec, studio blueprint, template config

**Visual Ledger**:
A lightweight per-**Brand** log recording past **Episode** visual choices, consulted as a soft pre-production guardrail to rotate tracked facets across consecutive **Episodes** without fighting a **Brand**'s intentional **Show Package** DNA.
_Avoid_: Exemplar library, style corpus, reference bank
