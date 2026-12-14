const statusLabels = {
  implemented: { label: "IMPLEMENTED", className: "status-working" },
  scaffold: { label: "SCAFFOLD", className: "status-scaffold" },
  planned: { label: "PLANNED", className: "status-planned" },
};

const runContextFields = [
  "commit",
  "measuredAt",
  "assetOrDataset",
  "deviceAndGpu",
  "browserOrRuntime",
  "resolution",
  "cameraAndLighting",
  "qualityTarget",
  "warmupAndMeasurementInterval",
];
const metricFields = [
  "assetBytes",
  "firstFrameMs",
  "fps",
  "frameTimeP50Ms",
  "frameTimeP95Ms",
  "cpuTimeMs",
  "gpuMemoryBytes",
  "visualError",
];

async function readJson(path) {
  const response = await fetch(path, { headers: { Accept: "application/json" } });
  if (!response.ok) throw new Error(`Could not load ${path}: ${response.status}`);
  return response.json();
}

function renderCapabilities(data) {
  const target = document.querySelector("#status-cards");
  if (!target || !Array.isArray(data.items)) return;
  target.replaceChildren(...data.items.map((item) => {
    const status = statusLabels[item.status] || statusLabels.planned;
    const card = document.createElement("article");
    card.className = "status-card";
    const pill = document.createElement("span");
    pill.className = `status-pill ${status.className}`;
    pill.textContent = status.label;
    const title = document.createElement("h3");
    title.textContent = item.title;
    const description = document.createElement("p");
    description.textContent = item.description;
    card.append(pill, title, description);
    return card;
  }));
}

function isValidRun(run) {
  if (!run || !runContextFields.every((field) => typeof run[field] === "string" && run[field].trim())) return false;
  if (!Array.isArray(run.representations) || run.representations.length < 2) return false;
  return run.representations.every((representation) =>
    typeof representation.name === "string" && representation.name.trim() &&
    metricFields.every((field) => Number.isFinite(representation[field]) && representation[field] >= 0)
  );
}

function formatNumber(value, digits = 2) {
  return new Intl.NumberFormat("en-US", { maximumFractionDigits: digits }).format(value);
}

function formatBytes(value) {
  if (value < 1024) return `${formatNumber(value, 0)} B`;
  const units = ["KiB", "MiB", "GiB", "TiB"];
  let size = value;
  let unit = -1;
  do {
    size /= 1024;
    unit += 1;
  } while (size >= 1024 && unit < units.length - 1);
  return `${formatNumber(size)} ${units[unit]}`;
}

function makeText(tag, className, text) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  element.textContent = text;
  return element;
}

function createRunTable(run) {
  const table = document.createElement("table");
  table.className = "results-table";
  const caption = document.createElement("caption");
  caption.textContent = "Measurements for this run; compare only under the recorded matching conditions.";
  table.append(caption);
  const headers = ["Representation", "Asset", "First frame", "FPS", "GPU frame p50 / p95", "CPU", "GPU memory", "Visual error"];
  const thead = document.createElement("thead");
  const headingRow = document.createElement("tr");
  headers.forEach((label) => headingRow.append(makeText("th", "", label)));
  thead.append(headingRow);
  const tbody = document.createElement("tbody");
  run.representations.forEach((representation) => {
    const row = document.createElement("tr");
    [
      representation.name,
      formatBytes(representation.assetBytes),
      `${formatNumber(representation.firstFrameMs)} ms`,
      formatNumber(representation.fps),
      `${formatNumber(representation.frameTimeP50Ms)} / ${formatNumber(representation.frameTimeP95Ms)} ms`,
      `${formatNumber(representation.cpuTimeMs)} ms`,
      formatBytes(representation.gpuMemoryBytes),
      formatNumber(representation.visualError, 4),
    ].forEach((value) => row.append(makeText("td", "", value)));
    tbody.append(row);
  });
  table.append(thead, tbody);
  return table;
}

function createRunCard(run) {
  const article = document.createElement("article");
  article.className = "verified-run";
  const titleRow = document.createElement("div");
  titleRow.className = "verified-run-heading";
  titleRow.append(
    makeText("h3", "", run.assetOrDataset),
    makeText("span", "run-commit", run.commit.slice(0, 7))
  );
  const context = document.createElement("p");
  context.className = "run-context";
  context.textContent = `${run.measuredAt} · ${run.deviceAndGpu} · ${run.browserOrRuntime} · ${run.resolution} · ${run.cameraAndLighting} · ${run.qualityTarget} · ${run.warmupAndMeasurementInterval}`;
  article.append(titleRow, context, createRunTable(run));
  return article;
}

function renderBenchmarkState(data) {
  const state = document.querySelector("#benchmark-state");
  const panel = document.querySelector("#benchmark-panel");
  const results = document.querySelector("#verified-results");
  if (!state || !panel || !results) return;

  const runs = Array.isArray(data.runs) ? data.runs : [];
  if (data.status === "verified" && runs.length > 0 && runs.every(isValidRun)) {
    state.textContent = `${runs.length} VERIFIED RUN${runs.length === 1 ? "" : "S"}`;
    state.setAttribute("aria-label", `${runs.length} verified benchmark runs`);
    panel.hidden = true;
    results.replaceChildren(...runs.map(createRunCard));
    return;
  }

  state.textContent = data.status === "not_measured" && runs.length === 0
    ? "NOT YET MEASURED"
    : "NO VERIFIED DATA";
  state.setAttribute("aria-label", "No verified benchmark results available");
  if (runs.length > 0 || data.status !== "not_measured") {
    const warning = makeText("p", "data-warning", "Benchmark records are incomplete or unverified; no values are displayed.");
    results.replaceChildren(warning);
  }
}

async function hydrateSite() {
  try {
    renderCapabilities(await readJson("./data/project.json"));
  } catch (error) {
    console.warn("Using the static capability fallback.", error);
  }
  try {
    renderBenchmarkState(await readJson("./data/benchmarks.json"));
  } catch (error) {
    const state = document.querySelector("#benchmark-state");
    if (state) state.textContent = "DATA UNAVAILABLE";
    console.warn("Benchmark data unavailable; the static no-results state remains visible.", error);
  }
}

hydrateSite();
