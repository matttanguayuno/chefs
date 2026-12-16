import { FerroExports } from "./ferroui.js";
import { loadModule } from "./ferroui-loader.js";

// Start-up marks on the page's performance timeline, for the load-time measurement.
try {
    const loaded = await loadModule({ script: "./chefs-browser.js", element: document.getElementById("out") });
    if (loaded) {
        const runtime = await loaded.createRuntime();
        performance.mark("module instantiated");
        FerroExports.attach(runtime);
        globalThis.chefs = runtime;
        runtime.runMain(globalThis.location.href);
        performance.mark("runMain end");
        document.documentElement.dataset.chefsReady = "true";
    }
} catch (error) {
    document.documentElement.dataset.chefsError = String(error);
    const splash = document.querySelector(".ferroui-splash");
    if (splash) {
        splash.setAttribute("role", "alert");
        splash.textContent = `Chefs could not start.\n${error}`;
    }
    console.error(error);
}
