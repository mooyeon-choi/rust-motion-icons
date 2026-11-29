pub(super) const LIGHTHOUSE: &str = r##"
<defs>
  <linearGradient id="beacon"><stop stop-color="#F8CD73" stop-opacity=".97"/><stop offset="1" stop-color="#FBE3AB" stop-opacity=".48"/></linearGradient>
  <clipPath id="tower"><path d="m9.75 10.23-2.06 9.72h8.65l-2.06-9.72Z"/></clipPath>
</defs>
<g stroke-width=".32">
  <g class="part"><path d="m12 7.8 10.24-3.13v6.22Z" fill="url(#beacon)" stroke="none"/><path d="m12 7.8 10.24-3.13M12 7.8l10.24 3.09" stroke="#D5AD68" stroke-width=".15"/></g>
  <path d="m9.75 10.23-2.06 9.72h8.65l-2.06-9.72Z" fill="#EEE3D0"/>
  <g clip-path="url(#tower)" stroke="none"><path d="m7.09 12.3 8.52-2.9.35 2.08-9.11 3.2Zm-.93 5.87 10.22-3.37.37 2.11-10.96 3.48Z" fill="currentColor"/><path d="m13.2 10.21 2.21 9.97h.98l-2.03-10.02Z" fill="currentColor" opacity=".24"/></g>
  <path d="M10.96 19.91v-2.26a1.03 1.03 0 0 1 2.06 0v2.26Z" fill="#304F5C"/><path d="M11.53 15.07v-1.13q.44-.64.9-.1v.9Z" fill="#384F57"/>
  <path d="M9.7 9.14V6.29h4.6v2.85Z" fill="#F7DC93"/><path d="m9.92 8.72 2.03-2.23m.11 2.3 1.92-2.11" stroke="#FFF6D7" stroke-width=".31"/><path d="M12 6.23v2.99"/>
  <path d="m8.86 6.18 3.13-2.88 3.15 2.88Z" fill="#AF6E55"/><path d="m12.01 3.51.88 2.3m-.89-2.52v-.74" stroke-width=".23"/>
  <path d="M8.18 9.78h7.64v.68H8.18Z" fill="currentColor"/><path d="M8.48 9.72V8.55h7.04v1.17m-5.68-1.17v1.17m4.32-1.17v1.17" stroke-width=".25"/>
  <path d="m2.05 21.46 3.33-1.47 2.59.41 1.01-.68h6.61l1.56.42 1.2-.22 2.97 1.49Z" fill="#A3B0A0" stroke-width=".28"/>
  <path d="m3.18 22.03 4.11-.02m1.12.36 6.68-.03m1.15-.37 3.11.01" stroke="#769C9A" stroke-width=".19"/>
</g>"##;

pub(super) const WINDMILL: &str = r##"
<defs>
  <g id="lattice-sail" stroke-width=".24"><path d="m11.91 10.71-1.32-8.36 2.82-.4.88 5.52-1.98.31.47 2.83Z" fill="#EBD7A5"/><path d="m11.47 2.28 1.24 7.83m-1.92-6.4 2.83-.41m-2.59 1.78 2.78-.42m-2.58 1.82 2.79-.44m-1.86-3.89.85 5.34" stroke="currentColor" fill="none"/></g>
</defs>
<g stroke-width=".33">
  <path d="M9.71 9.8h4.58l3.39 10.86H6.32Z" fill="#ECDABD"/>
  <path d="M12.33 9.84h1.96l3.39 10.82H14.7Z" fill="#D1B78D" stroke="none"/>
  <path d="M8.7 10.46q.67-2.82 3.3-3.38 2.63.56 3.3 3.38Z" fill="#96714F"/>
  <path d="M8.77 14.86h6.43m-5.49-.94h.94m3.59 2.7h1.19m-6.58.67h1.04m-.69.57h.68m4.03.55h.78" stroke="#AB8868" stroke-width=".18"/>
  <path d="M10.72 20.57v-2.45a1.28 1.28 0 0 1 2.56 0v2.45Z" fill="currentColor"/>
  <path d="M11.43 18.1v2.1m.66-2.19v2.19m.55-2.13v2.13" stroke="#D5BD96" stroke-width=".13"/>
  <path d="M5.74 20.7h12.52l.56.79H5.18Z" fill="#B69772"/>
  <g class="part"><use href="#lattice-sail"/><use href="#lattice-sail" transform="rotate(90 12 10.7)"/><use href="#lattice-sail" transform="rotate(180 12 10.7)"/><use href="#lattice-sail" transform="rotate(270 12 10.7)"/>
    <circle cx="12" cy="10.7" r="1.11" fill="currentColor"/><circle cx="12" cy="10.7" r=".62" fill="#C79F65"/><path d="m11.72 10.95.55-.5" stroke-width=".2"/>
  </g>
</g>"##;

pub(super) const BALLOON: &str = r##"
<defs><clipPath id="silk"><path d="M10.65 2.31c4.05 0 7.42 2.77 7.42 6.79 0 3.28-2.16 5.86-5.15 8.12H8.4C5.4 15.05 3.2 12.42 3.2 9.1c0-4.02 3.41-6.79 7.45-6.79Z"/></clipPath></defs>
<g stroke-width=".31">
  <path d="M17.59 16.91c-.86-.06-1.02-1.22-.26-1.54.26-.13.51-.13.74-.05.42-1.24 2.04-1.4 2.68-.17 1.4-.22 2.13 1.71.45 1.76Z" fill="#D5E7E0" stroke="#98B8B2"/>
  <path d="M18.7 17.64h2.55m-4.25.64h1.71" stroke="#AAC7BC" stroke-width=".18"/>
  <g class="part">
    <path d="M10.65 2.31c4.05 0 7.42 2.77 7.42 6.79 0 3.28-2.16 5.86-5.15 8.12H8.4C5.4 15.05 3.2 12.42 3.2 9.1c0-4.02 3.41-6.79 7.45-6.79Z" fill="#E9BE9F"/>
    <g clip-path="url(#silk)">
      <path d="M10.65 2.31c-4.91 1.71-6.38 7.94-1.66 14.91H8.4c-7.66-5.77-7.48-12.99 2.25-14.91Zm0 0c4.91 1.71 6.38 7.94 1.66 14.91h.61c7.66-5.77 7.46-12.99-2.27-14.91Z" fill="currentColor" stroke="none"/>
      <path d="M10.65 2.31c-2.4 3.15-2.68 9.23-.77 14.91h1.55c1.9-5.69 1.61-11.76-.78-14.91Z" fill="currentColor" stroke="none"/>
      <path d="M2.93 8.27q7.5 2.37 15.41 0m-15.08 2.3q7.05 2.52 14.68.03" stroke="#F8DDB9" stroke-width=".22"/>
      <path d="m3.29 8.96 1.28 1.1 1.65-.44 1.66 1.09 2.75-.65 2.76.65 1.67-1.09 1.65.44 1.24-1.08" stroke="#EACE8C" stroke-width=".24"/>
    </g>
    <path d="M8.32 17.03h4.67l-.17.49H8.55Z" fill="#AF7F56"/>
    <path d="m8.68 17.5.58 1.85m3.38-1.85-.58 1.85m-1.99-1.85.22 1.85m1-1.85-.23 1.85" stroke="#8B684E" stroke-width=".18"/>
    <path d="M8.71 19.24h3.93l-.36 2.05H9.07Z" fill="#C79963"/><path d="m9.15 19.86 3.05.22m-2.92.34 2.8.2m-2.4-1.22.38 1.55m.52-1.55.35 1.58m.52-1.58.33 1.55" stroke="#85664D" stroke-width=".12"/>
  </g>
</g>"##;

pub(super) const CAMPFIRE: &str = r##"
<defs><linearGradient id="ember" x2=".23" y2="1"><stop stop-color="#EDAF55"/><stop offset=".54" stop-color="#DF7E47"/><stop offset="1" stop-color="currentColor"/></linearGradient></defs>
<g stroke-width=".35">
  <g class="part">
    <path d="M12.14 2.94c.46 3.17 3.39 4.93 4.23 7.59.2.64.28 1.31.2 2.02q1.32-1.39 1.43-3.11c2.34 3.33 1.4 8.2-4.82 8.83-4.79.48-8.06-2.21-7.83-5.4.17-2.37 1.68-4.32 2.43-5.72q.13 2 1.08 3.03c1.6-1.85 2.81-4.2 3.28-7.24Z" fill="url(#ember)"/>
    <path d="M11.39 9.7q-.85 2.21-1.8 3.24-.43-.54-.58-1.36c-1.54 2.29-.8 4.96 2.32 5.72 3.3.8 5.31-1.34 5.1-3.76q-.44.64-1.29 1.03c.32-2.62-2.18-3.61-2.06-6.09q-1.07.91-1.51 3.15Z" fill="#FFD07C" stroke="none"/>
    <path d="M12.6 12.76c.21 1.19 1.57 1.85 1.51 2.83-.05.84-.74 1.33-1.53 1.24-1.48-.15-1.59-1.35-1.09-2.21q.69-.81 1.11-1.86Z" fill="#FFF0B4" stroke="none"/>
    <path d="M8.5 4.65q.73-1.53.04-2.24-1.13 1.47-.04 2.24Zm7.42 2.0q.21-1.29 1.08-1.74.24 1.37-1.08 1.74Z" fill="#DB9651" stroke="none"/>
  </g>
  <path d="m4.13 20.46 14.99-4.14c.9-.24 1.59 1.36.61 1.73L4.71 22.09Z" fill="#A27958"/><ellipse cx="4.42" cy="21.25" rx=".66" ry=".86" transform="rotate(-15 4.42 21.25)" fill="#E6BB83"/>
  <path d="m3.84 16.51 15.22 4.03-.52 1.69-15.15-4.16c-.8-.29-.52-1.68.45-1.56Z" fill="#8B6652"/>
  <ellipse cx="18.87" cy="21.34" rx=".78" ry=".97" transform="rotate(16 18.87 21.34)" fill="#DAAC72"/>
  <path d="m5.02 17.3 6.11 1.61m1.14.29 3.67.98m.31-2.3 2.36-.65m-12.8 3.73 2.12-.6m6.86.16 1.95.55" stroke="#E1B580" stroke-width=".18"/>
  <path d="M18.99 20.93q-.46.14-.37.56m-14.16-.6q-.3.14-.13.62" stroke="#926945" stroke-width=".15"/>
</g>"##;
