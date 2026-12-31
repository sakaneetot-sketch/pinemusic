// Packages the Scratch .sb3 into one standalone HTML file (TurboWarp runtime).
// Extension scripts are served from ./ext because this build machine has no
// access to extensions.turbowarp.org.
const fs = require('fs');
const path = require('path');
const Module = require('module');

const EXT_MAP = {
  'https://extensions.turbowarp.org/Lily/Assets.js': 'Assets.js',
  'https://extensions.turbowarp.org/files.js': 'files.js',
  'https://extensions.turbowarp.org/iframe.js': 'iframe.js',
  'https://extensions.turbowarp.org/lab/text.js': 'text.js',
};

// Intercept cross-fetch used by the packager for extension downloads.
const realLoad = Module._load;
Module._load = function (request, parent, isMain) {
  if (request === 'cross-fetch') {
    const real = realLoad.apply(this, arguments);
    const localFetch = async (url, opts) => {
      const name = EXT_MAP[String(url)];
      if (name) {
        const body = fs.readFileSync(path.join(__dirname, 'ext', name), 'utf8');
        return { ok: true, status: 200, text: async () => body, arrayBuffer: async () => Buffer.from(body) };
      }
      return real.default(url, opts);
    };
    const wrapped = Object.assign(localFetch, real, { default: localFetch });
    return wrapped;
  }
  return realLoad.apply(this, arguments);
};

const Packager = require('@turbowarp/packager');

const [, , input, output] = process.argv;

(async () => {
  const data = fs.readFileSync(input);
  const project = await Packager.loadProject(data, (type, a, b) => {
    if (type === 'assets') console.log(`assets ${a}/${b}`);
  });
  const packager = new Packager.Packager();
  packager.project = project;
  packager.options.turbo = false;
  packager.options.framerate = 30;
  packager.options.maxClones = 10;
  packager.options.app.name = 'Pine Music Player';
  const result = await packager.package();
  fs.writeFileSync(output, result.data);
  console.log('wrote', output, result.type, result.data.length, 'bytes');
})().catch((e) => { console.error(e); process.exit(1); });
