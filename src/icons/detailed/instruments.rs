pub(super) const PRISM: &str = r##"
<defs>
  <linearGradient id="glass" x1="0" y1="0" x2=".9" y2="1"><stop stop-color="#EDFDF9"/><stop offset=".55" stop-color="#B7DCE5"/><stop offset="1" stop-color="currentColor"/></linearGradient>
</defs>
<g stroke-width=".28" stroke-linejoin="round">
  <path d="M9.1 3.2 14.4 4.8 18.5 17.9 14.2 20.1 2.9 17.8Z" fill="url(#glass)"/>
  <path d="M9.1 3.2 14.2 20.1 2.9 17.8Z" fill="#E5FAFD" fill-opacity=".42"/>
  <path d="M9.1 3.2 14.4 4.8 18.5 17.9 14.2 20.1Z" fill="currentColor" fill-opacity=".21"/>
  <path d="m3.4 17.6 10.7 2 .65-.36M9.65 4.2l3.7 13.2" stroke="#F9FFFF" stroke-width=".26"/>
  <path d="m5.7 14.5 1.35-3.25m-.76 3.85.7-1.7m4.6 2.85.63 1.95" stroke="white" opacity=".92"/>
  <path d="m.9 9.7 5.05 1.14" stroke="currentColor" stroke-width=".83"/>
  <path d="m.9 9.7 5.05 1.14" stroke="#EFFFFD" stroke-width=".32"/>
  <path d="m5.95 10.84 7.2 1.05-5.84 4.35 2.18-6.15" stroke="#F5FFFF" stroke-width=".21" opacity=".82"/>
  <path d="m5.95 10.84 7.2 1.05 3.13-.85m-3.13.85 3.52.41m-3.52-.41 3.87 1.52" stroke-width=".24"/>
</g>
<g transform="translate(13.15 11.89)" stroke="none">
  <g transform="rotate(-23)"><g class="part"><path d="M0 0 9.2-1.0 9.2.17Z" fill="#D85B52"/><path d="M0 0 9.2.17 9.2.53Z" fill="#F1A64E"/></g></g>
  <g transform="rotate(5)"><g class="part" style="--phase:.06"><path d="M0 0 9.05-.65 9.05.38Z" fill="currentColor"/><path d="M0 0 9.05-.65 9.05-.27Z" fill="#91BADD"/></g></g>
  <g transform="rotate(29)"><g class="part" style="--phase:.12"><path d="M0 0 9.05-.32 9.05.75Z" fill="#268D87"/><path d="M0 0 9.05-.32 9.05-.01Z" fill="#8ED9B9"/></g></g>
</g>
<circle cx="13.15" cy="11.89" r=".25" fill="#FFF" stroke="none"/>"##;

pub(super) const HOURGLASS: &str = r##"
<defs>
  <path id="vessel" d="M7.95 4.55h8.1c0 3.65-1.36 4.99-3.15 6.35q-.65.5 0 1.01c1.79 1.32 3.15 2.85 3.15 6.34h-8.1c0-3.49 1.36-5.02 3.15-6.34q.65-.51 0-1.01c-1.79-1.36-3.15-2.7-3.15-6.35Z"/>
  <clipPath id="sand-glass"><use class="part" href="#vessel"/></clipPath>
</defs>
<g stroke-width=".45">
  <path d="M4.25 10.7v9.4h15.4v-9.4l-.88-.34v8.49H5.13v-8.49Z" fill="currentColor"/>
  <path d="M2.8 21.25h18.4l-.85-1.6H3.65Z" fill="#BC9264"/>
  <path d="M3.8 20.43h16.4" stroke="#F2D3A3" stroke-width=".2"/>
  <path d="M4.22 11.4h15.56" stroke-width=".57"/>
  <g class="part"><use href="#vessel" fill="#D8ECEB" fill-opacity=".8" stroke="none"/></g>
  <g clip-path="url(#sand-glass)" stroke="none">
    <path d="M1 14.85q6.2-.35 11-2.14 4.8 1.8 11 2.14v6.45H1Z" fill="#CD9042"/>
    <path d="M2 15.65q6.2-.63 10-2.12 4.3 1.6 9.95 2.06" stroke="#F2C876" stroke-width=".42"/>
    <path d="m9.3 16.6.3-.1m1 .35.38-.12m2.62-.35.4.13m-1.75-1.51.32.05m1.54 2.35.3-.15" stroke="#886047" stroke-width=".18"/>
  </g>
  <g class="part">
    <use href="#vessel"/><path d="M8.7 5.29q.01 2.85 2.47 4.87M14.92 14.49q.48 1.16.47 2.3" stroke="#FFF" stroke-width=".35"/>
    <path d="M7.1 3.65h9.8v1.03H7.1Zm0 14.47h9.8v1.03H7.1Z" fill="#BD956C"/>
    <path d="M7.55 4.05h8.85m-8.85 14.49h8.85" stroke="#F5DAB1" stroke-width=".19"/>
  </g>
  <g fill="#DFB47B"><circle cx="4.68" cy="11.4" r=".65"/><circle cx="19.32" cy="11.4" r=".65"/></g>
</g>"##;

pub(super) const GUITAR: &str = r##"
<g transform="rotate(39 12 12)" stroke-width=".38">
  <path d="M12 7.65c2.29 0 3.44 1.43 3.44 2.95 0 1.53-.87 2.15-.7 3.18.24 1.46 2 2.13 2 4.55 0 2.66-2.09 4.17-4.74 4.17s-4.74-1.51-4.74-4.17c0-2.42 1.76-3.09 2-4.55.17-1.03-.7-1.65-.7-3.18 0-1.52 1.15-2.95 3.44-2.95Z" fill="#E9BC82"/>
  <path d="M9.32 10.67c-.05-.99.66-1.95 1.66-2.25m-3.03 9.33c-.36 1.33.18 2.79 1.48 3.52m5.12-.28c.8-.66 1.2-1.57 1.18-2.4" stroke="#BD8655" stroke-width=".22"/>
  <path d="M13.35 13.41c.22.25.44.57.72.71.67.32.98-.65 1.07-1.26.09-.57-.11-1.11-.48-1.42l-.76.27Z" fill="currentColor" stroke="none"/>
  <circle cx="12" cy="12.25" r="1.66" fill="#E8CB95"/><circle cx="12" cy="12.25" r="1.36" fill="#4F372F"/>
  <path d="M11.45 3.7h1.1l.34 7.55h-1.78Z" fill="currentColor"/>
  <path d="m11.46 3.9-.35-2.46.4-.53h1.03l.38.53-.38 2.46Z" fill="#A67450"/>
  <path d="M10.67 1.65h.45m-.36.75h.49m-.37.76h.51m1.25-1.51h.65m-.72.75h.59m-.66.76h.49" stroke-width=".33"/>
  <path d="M11.44 5.04h1.15m-1.18.87h1.22m-1.26.84h1.3m-1.33.73h1.36m-1.4.69h1.44m-1.47.64h1.48m-1.5.61h1.54m-1.56.55h1.59" stroke="#DABA8D" stroke-width=".14"/>
  <path d="M10.33 17.65h3.34v.76h-3.34Z" fill="currentColor"/>
  <path d="m11.76 3.94-.24 13.95m.48-13.95v13.95m.24-13.95.24 13.95" stroke="#FAE5BB" stroke-width=".097"/>
</g>
<g class="part" stroke-width=".32"><path d="M13.9 10.92c1.25-.81 2.7-.73 3.18-.01.5.77.1 1.91-1.06 2.91l-1.78 1.26c-.62-1.13-1.09-3.26-.34-4.16Z" fill="#529B8F"/><path d="M14.45 11.44q.99-.59 1.73-.31" stroke="#D5F3D8" stroke-width=".29"/></g>"##;
