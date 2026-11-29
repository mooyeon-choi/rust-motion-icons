pub(super) const SUNFLOWER: &str = r##"
<defs>
  <g id="corolla-petal"><path d="M11.35 6.23c-1.03-1.46-.69-3.05.56-4.32.97 1.22 1.42 3.07.64 4.35Z"/><path d="M11.97 3.15q.35 1.51.04 2.91" fill="none" stroke="currentColor" stroke-width=".12"/></g>
  <g id="petal-quarter"><use href="#corolla-petal"/><use href="#corolla-petal" transform="rotate(30 12 8.3)"/><use href="#corolla-petal" transform="rotate(60 12 8.3)"/></g>
  <g id="corolla"><use href="#petal-quarter"/><use href="#petal-quarter" transform="rotate(90 12 8.3)"/><use href="#petal-quarter" transform="rotate(180 12 8.3)"/><use href="#petal-quarter" transform="rotate(270 12 8.3)"/></g>
</defs>
<g stroke-width=".31">
  <path d="M12.03 12.5c-.98 3.5-.5 6.58.23 9.69" stroke="#527B49" stroke-width=".76"/>
  <path d="M11.75 18.71c-3.3.41-6.55-1.45-7.14-5.24 3.8-.19 6.56 1.36 7.14 5.24Zm.2 1.23c.6-3.34 3.85-5.16 7.32-4.81-.64 3.29-3.77 5.33-7.32 4.81Z" fill="#739456" stroke="#527647"/>
  <path d="m5.46 14.2 6.32 4.5m-4.97-3.54.45 1.42m1.78-.05.39 1.39m.2-1.24-.06-1.36m8.83.63-6.39 3.97m4.46-2.76-1.54-.19m.66.74-.45 1.37" stroke="#DAE0A1" stroke-width=".2"/>
  <g class="part">
    <use href="#corolla" transform="rotate(15 12 8.3)" fill="#D89D36" stroke-width=".23"/>
    <use href="#corolla" fill="#F9CB51" stroke-width=".23"/>
    <circle cx="12" cy="8.3" r="2.69" fill="currentColor"/><circle cx="12" cy="8.3" r="2.17" fill="#775035" stroke="#E0AB53" stroke-width=".19"/>
    <path d="m11.55 6.87.18.23m.62-.29.21.25m.48.19.18.24m-2.14-.03.14.24m.69-.16.16.26m.6-.16.17.27m.68.08.14.24m-2.81-.18.14.25m.61-.18.15.27m.64-.12.16.27m.53-.05.17.26m.58.02.12.22m-2.82-.08.16.28m.52-.15.16.27m.62-.12.16.25m.6-.04.15.25m-1.76.06.16.26m.58.02.18.24" stroke="#E7B96B" stroke-width=".21"/>
  </g>
</g>"##;

pub(super) const CAT: &str = r##"
<g stroke-width=".36">
  <g class="part"><path d="M13.15 18.04c3.35 1.14 5.59-.66 5.18-3.62-.32-2.27-1.53-3.57-.81-5.43.37-.95 1.25-1.65 2.06-1.31.62.26.7.95.26 1.52-.76.98-.19 2.4.49 4.04 2.02 4.91-.93 8.89-6.83 7.23Z" fill="currentColor"/>
    <path d="M17.51 9.47q.91.64 1.75.43m-1.51 1.52q.88.45 1.94.03m-1.52 1.67q.94.29 1.92-.17" stroke="#E6C6A8" stroke-width=".49"/>
  </g>
  <path d="m3.31 3.04 3.92 2.39q1.5-.47 3.32-.08l3.42-2.55.31 4.85c1.01 1.79.53 3.73-.74 4.93 1.73 1.6 3.35 4.16 2.78 6.65-.38 1.68-1.98 2.34-3.88 2.34H4.88q-1.07-.23-.69-1.06.16-.43 1.21-.73l-.28-5.94q-2.84-1.51-2.03-4.78Z" fill="currentColor"/>
  <path d="m4.04 4.18 2.25 1.68-2.32 1.14Zm9.28-.22.13 2.74-2.25-.75Z" fill="#DBAA9C" stroke="none"/>
  <path d="M6.55 13.38q2.59 1.02 5.8-.26-.85 2.65-1.93 3.58-1 .95-.94 2.91-.81-2.47-1.68-3.8-.71-1.09-1.25-2.43Z" fill="#E4D1BB" stroke="none"/>
  <path d="M4.65 8.94q1.2-.99 2.49-.05-1.01 1.29-2.49.05Zm4.83-.2q1.24-.98 2.49-.36-.8 1.43-2.49.36Z" fill="#F5D28F" stroke="none"/>
  <path d="m5.97 8.55.03.64m4.77-1 .05.71" stroke="#473C51" stroke-width=".29"/>
  <path d="m7.31 10.11 1.53-.1-.67.91Z" fill="#E5AD9E" stroke="none"/>
  <path d="M8.18 10.82q-.03.9-1.08.94m1.09-.93q.23.69 1.18.63m-4.58-.77-2.97-.31m3.09.98-2.58.66m8.41-1.53 3.01-.8m-2.83 1.42 3.11.04" stroke="#CDBBB9" stroke-width=".2"/>
  <path d="m7.17 5.76.61 1.12m.58-1.43.21 1.25m.91-1.14-.36 1.08m3.92 7.74 1.17.41m-.87.43 1.39.51m-3.67 4.13q-.28-2.4 1.5-3.15m-4.37.78.06 2.49-1.2.43m4.2-.32q1.06-.69 2.25.03" stroke="#C4ADC1" stroke-width=".28"/>
</g>"##;

pub(super) const WHALE: &str = r##"
<g class="part" stroke="#64A6AB" stroke-width=".53">
  <path d="M8.01 9.69c.12-2.16-.51-4.41-2.68-4.55q-.73-.03-1.15.39m3.87 4.09c.28-2.99 1.19-6.07 3.46-6.16q.72-.04 1.01.46"/>
  <path d="M8.05 8.8q1.6-3.57 3.22-2.99" stroke="#A5D5C8" stroke-width=".29"/>
  <g fill="#70B8BC" stroke="none"><path d="M3.75 5.77q-.98.58-.79 1.05.17.43.61.12.33-.24.18-1.17Zm9.22-1.21q1.03.35.96.86-.06.37-.48.32-.44-.08-.48-1.18Z"/><circle cx="5.15" cy="3.74" r=".26"/><circle cx="11.99" cy="2.45" r=".25"/></g>
</g>
<g stroke-width=".34">
  <path d="M1.45 13.23c.25-2.93 2.64-4.4 5.78-4.29 3.52-.1 5.18 1.29 7.18 2.77 1.46 1.07 3.02 1.44 4.47.42-1.49-.48-2.56-1.93-2.53-3.93 1.79.03 3.06 1 3.82 2.31q.94-1.89 2.48-2.53c.36 2.51-.48 4.15-2.1 5.28-.57 3.34-2.81 5.62-6.47 6.64-5.38 1.5-13.13-.66-12.63-6.67Z" fill="currentColor"/>
  <path d="M1.78 14.91c1.25.8 3.27 1.1 5.46.58 3.51-.85 5.34.72 7.87.56q2.68-.18 4.36-1.73c-1.26 3.76-5.17 5.76-9.17 5.73-4.73-.02-7.62-1.8-8.52-5.14Z" fill="#B2D1C7" stroke="none"/>
  <path d="M3.73 16.3q.4 1.18 1.63 1.84m.1-1.67q.56 1.66 2.04 2.43m-.12-2.59q.84 1.98 2.51 2.95m-.24-2.91q.8 1.72 2.02 2.44" stroke="#699598" stroke-width=".19"/>
  <path d="M9.45 14.14q1.13 2.98 4.66 3.36-1.57-1.82-2.24-3.2" fill="currentColor"/>
  <path d="M2.59 14.29q1.5 1.39 3.86.47m6.04-3.42q1.78 1.37 3.25 1.63m2.22-3.58 1.41 1.83m2.24-1.73-1.24 1.84" stroke="#8CB9BC" stroke-width=".22"/>
  <circle cx="5.97" cy="12.64" r=".63" fill="#EEE5C8"/><circle cx="6.02" cy="12.67" r=".32" fill="#283E4D" stroke="none"/><circle cx="6.11" cy="12.55" r=".10" fill="#FFF" stroke="none"/>
  <path d="m7.58 9.52.88-.04M4 10.42l.37-.13m.21.53.32-.12m.33-.74.32-.08" stroke="#B1D6D5" stroke-width=".2"/>
</g>"##;

pub(super) const PLANET: &str = r##"
<defs>
  <clipPath id="disc"><circle cx="12" cy="13.35" r="6.55"/></clipPath>
  <linearGradient id="atmosphere" x2=".94" y2=".75"><stop stop-color="#F5D4A7"/><stop offset=".55" stop-color="#DDAE80"/><stop offset="1" stop-color="currentColor"/></linearGradient>
</defs>
<g stroke-width=".32">
  <ellipse cx="12" cy="13.35" rx="10.72" ry="2.64" transform="rotate(-22 12 13.35)" stroke-width="1" stroke="#C6A97C"/>
  <circle cx="12" cy="13.35" r="6.55" fill="url(#atmosphere)"/>
  <g clip-path="url(#disc)" stroke="none">
    <path d="M5.35 9.02q6.3 4.24 13.57.64v1.32q-6.58 3.44-13.57-.61Z" fill="#ACA18A"/>
    <path d="M4.79 11.81q7.24 4.25 15.15.29v.89q-7.01 3.52-15.41-.25Z" fill="#EFCC99"/>
    <path d="M5.42 14.5q6.75 4.19 13.74.59l-.27 1.52q-6.03 3.08-12.83-.55Z" fill="currentColor" opacity=".46"/>
    <path d="M8.22 8.56q4.89 2.53 10.19.22m-10.42 8.2q5.24 2.5 10.36-.14" stroke="#F2CEA1" stroke-width=".26"/>
    <ellipse cx="14.57" cy="12.41" rx="1.18" ry=".37" transform="rotate(-6 14.57 12.41)" fill="#B77255"/>
  </g>
  <path d="M2.08 17.33c.61 1.54 5.56.78 10.91-1.35 5.58-2.23 9.58-5.14 8.94-6.67" stroke="currentColor" stroke-width="1.31"/>
  <path d="M2.08 17.33c.61 1.54 5.56.78 10.91-1.35 5.58-2.23 9.58-5.14 8.94-6.67" stroke="#EDD6A9" stroke-width=".77"/>
  <g class="part"><circle cx="12" cy="3.65" r="1.4" fill="#D5E3DC"/><path d="M11.18 4.51q.98.13 1.59-1.11" stroke="#A7BBB4" stroke-width=".21"/><circle cx="11.64" cy="3.29" r=".23" fill="#A7BBB4" stroke="none"/></g>
</g>"##;

pub(super) const CLOUD: &str = r##"
<defs><linearGradient id="nimbus" x2=".3" y2="1"><stop stop-color="#C7DEDE"/><stop offset=".46" stop-color="#93B7C3"/><stop offset="1" stop-color="currentColor"/></linearGradient>
  <g id="drop"><path d="M.33-1.26C.56-.36.84.55.18 1.04c-.53.41-1.23.08-1.27-.49-.05-.55.59-1.06 1.42-1.81Z" fill="#63ABAF"/><path d="M-.58.42q-.09.3.19.42" stroke="#F1F7E4" stroke-width=".16"/></g>
</defs>
<g stroke-width=".36">
  <path d="M5.35 14.49c-2.46 0-4.01-1.61-3.99-3.72.03-2.25 1.72-3.86 3.98-3.91.82-2.63 3.13-4.31 5.98-4.31 2.64 0 4.88 1.56 5.88 3.96 2.68-.34 5.02 1.35 5.14 3.88.13 2.42-1.69 4.1-4.05 4.1Z" fill="url(#nimbus)"/>
  <path d="M2.36 11.87c1.72 1.84 4.04 1.23 4.78-.01 1.52 1.51 4.01 1.5 5.37-.06 1.51.9 3.15.64 4.16-.62 1.49.6 3.75.27 4.71-.93" stroke="#E7F0DF" opacity=".68" stroke-width=".24"/>
  <path d="M6.49 7.24q.99-2.74 3.66-3.28m1.01-.1q1.44-.03 2.46.71M3.43 8.82q.53-.61 1.4-.7" stroke="#EEF3E4" stroke-width=".35"/>
  <path d="m14.12 7.35.52-.48m.12 1.17.98-.91m.1 1.27 1.25-1.02" opacity=".52" stroke-width=".18"/>
  <g transform="translate(6.55 17.08)"><use class="part" href="#drop"/></g>
  <g transform="translate(11.75 18.71)"><use class="part" style="--phase:.15" href="#drop"/></g>
  <g transform="translate(17.28 16.95)"><use class="part" style="--phase:.28" href="#drop"/></g>
</g>"##;
