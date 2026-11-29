pub(super) const MOSAIC: &str = r##"
<defs>
  <clipPath id="fm-frame"><rect width="24" height="13.5"/></clipPath>
  <path id="fm-tile" d="M0 0h3.56v3.56H0Z"/>
  <g id="fm-fan"><use href="#fm-tile"/><path d="M0 0a3.56 3.56 0 0 1 3.56 3.56H0Z" fill="#F9DDA2"/>
    <path d="M0 .65a2.91 2.91 0 0 1 2.91 2.91M0 1.3a2.26 2.26 0 0 1 2.26 2.26M0 1.95a1.61 1.61 0 0 1 1.61 1.61" fill="none" stroke="#543F34" stroke-width=".085"/></g>
  <g id="fm-disc"><use href="#fm-tile"/><circle cx="1.78" cy="1.78" r="1.48" fill="#F5C877"/>
    <path d="M1.78.3a1.48 1.48 0 0 0 0 2.96Z" fill="#E97D59"/><circle cx="1.78" cy="1.78" r=".36" fill="#2B514D"/></g>
  <g id="fm-stairs"><use href="#fm-tile"/><path d="M0 2.67h.89v-.89h.89V.89h.89V0h.89v3.56H0Z" fill="#9DC6AB"/>
    <path d="m.32 2.36 2.05-2.05M1.15 3.23l2.08-2.08" stroke="#F5DCA4" stroke-width=".1"/></g>
  <g id="fm-half"><use href="#fm-tile"/><path d="M0 0h3.56a3.56 3.56 0 0 1-3.56 3.56Z" fill="#C95749"/>
    <path d="M.23.23h2.95a3.04 3.04 0 0 1-2.95 2.95Z" stroke="#F2C78D" stroke-width=".09" fill="none"/></g>
</defs>
<g clip-path="url(#fm-frame)" stroke="none">
  <rect width="24" height="13.5" fill="#EFE4CB"/>
  <path d="M.94 1.2h22.12v11.1H.94Z" fill="#D2BDA1"/>
  <path d="M1.06 1.29h21.87v10.91H1.06Z" fill="#503F39"/>
  <path d="M1.08 4.91H22.9M1.08 8.56H22.9m-18.2-7.2v10.72M8.35 1.36v10.72M12 1.36v10.72m3.65-10.72v10.72m3.65-10.72v10.72" fill="none" stroke="#CCB79B" stroke-width=".055"/>
  <g transform="translate(1.09 1.32)" fill="currentColor"><g class="part"><use href="#fm-fan"/></g></g>
  <g transform="translate(4.74 1.32)" fill="#D98551"><g class="part" style="--phase:.05"><use href="#fm-half"/></g></g>
  <g transform="translate(8.39 1.32)" fill="#2E746B"><g class="part" style="--phase:.1"><use href="#fm-stairs"/></g></g>
  <g transform="translate(12.04 1.32)" fill="#AD5347"><g class="part" style="--phase:.15"><use href="#fm-disc"/></g></g>
  <g transform="translate(15.69 1.32)" fill="currentColor"><g class="part" style="--phase:.2"><use href="#fm-fan"/></g></g>
  <g transform="translate(19.34 1.32)" fill="#EAB556"><g class="part" style="--phase:.25"><use href="#fm-half"/></g></g>
  <g transform="translate(4.65 8.53) rotate(180)" fill="#C5784D"><g class="part" style="--phase:.05"><use href="#fm-disc"/></g></g>
  <g transform="translate(8.3 8.53) rotate(180)" fill="#2E746B"><g class="part" style="--phase:.1"><use href="#fm-fan"/></g></g>
  <g transform="translate(11.95 8.53) rotate(180)" fill="currentColor"><g class="part" style="--phase:.15"><use href="#fm-half"/></g></g>
  <g transform="translate(15.6 8.53) rotate(180)" fill="#38776A"><g class="part" style="--phase:.2"><use href="#fm-stairs"/></g></g>
  <g transform="translate(19.25 8.53) rotate(180)" fill="#B95446"><g class="part" style="--phase:.25"><use href="#fm-disc"/></g></g>
  <g transform="translate(22.9 8.53) rotate(180)" fill="currentColor"><g class="part" style="--phase:.3"><use href="#fm-stairs"/></g></g>
  <g transform="translate(1.09 8.62)" fill="#2E746B"><g class="part" style="--phase:.1"><use href="#fm-half"/></g></g>
  <g transform="translate(4.74 8.62)" fill="currentColor"><g class="part" style="--phase:.15"><use href="#fm-stairs"/></g></g>
  <g transform="translate(8.39 8.62)" fill="#BF604C"><g class="part" style="--phase:.2"><use href="#fm-fan"/></g></g>
  <g transform="translate(12.04 8.62)" fill="currentColor"><g class="part" style="--phase:.25"><use href="#fm-disc"/></g></g>
  <g transform="translate(15.69 8.62)" fill="#288274"><g class="part" style="--phase:.3"><use href="#fm-half"/></g></g>
  <g transform="translate(19.34 8.62)" fill="#A95643"><g class="part" style="--phase:.35"><use href="#fm-fan"/></g></g>
  <path d="M.5 1.02v-.4h.42m22.16 0h.42v.4m0 11.46v.4h-.42m-22.16 0H.5v-.4" fill="none" stroke="#7B7568" stroke-width=".07"/>
</g>"##;

pub(super) const ORBIT: &str = r##"
<defs>
  <clipPath id="ot-frame"><rect width="24" height="13.5"/></clipPath>
  <pattern id="ot-stars" width="4.4" height="3.8" patternUnits="userSpaceOnUse"><path d="m.52.66.07.07m2.73 1.81.03.02m-1.89.9.03.02" stroke="#A1CAC3" stroke-width=".1"/></pattern>
  <linearGradient id="ot-sun" x2="1" y2="1"><stop stop-color="#FFF0A1"/><stop offset=".53" stop-color="#F5A452"/><stop offset="1" stop-color="#C75548"/></linearGradient>
  <path id="ot-spark" d="M0-.36v.72m-.32-.36h.64"/>
</defs>
<g clip-path="url(#ot-frame)" stroke="none">
  <rect width="24" height="13.5" fill="#142A3C"/><rect width="24" height="13.5" fill="url(#ot-stars)"/>
  <g fill="none" stroke-width=".07" stroke="#ABC9AC" opacity=".47"><path d="M.6 10.8 2.4 9.4 4.8 10.6l1 .1M18.25 3.2l2-.7 2.75 1.08.4-.64"/><path d="M.85 1.2V.66h.55m21.2 0h.55v.54M.85 12.3v.54h.55m21.2 0h.55v-.54"/></g>
  <g stroke="#DAE4C0" stroke-width=".085"><use href="#ot-spark" x="3.6" y="3.5"/><use href="#ot-spark" x="21.2" y="10.1"/><use href="#ot-spark" x="19.2" y="1.3"/></g>
  <g transform="translate(11.7 6.75)">
    <g fill="none"><circle r="2.4" stroke="#DBA55D" stroke-width=".065"/><circle r="2.62" stroke="#DBA55D" stroke-width=".065" stroke-dasharray=".08 .29"/>
      <g stroke="currentColor" stroke-width=".08"><circle r="3.55"/><circle r="5.12" stroke-dasharray=".22 .13"/><circle r="7.1"/><circle r="9.35" stroke-dasharray=".06 .15" stroke-width=".12"/></g>
      <path d="M-8.12 4.65a9.35 9.35 0 0 1 .24-9.75m14.4-.13a7.1 7.1 0 0 1 .58 3.68" stroke="#E2A960" stroke-width=".15"/>
    </g>
    <circle r="1.99" fill="url(#ot-sun)"/>
    <g fill="none" stroke="#FEDEA1" stroke-width=".085"><path d="M-1.48-.69q.66.14 1.27-.13t1.61-.3M-1.55-.25q.78.17 1.34-.09M.19.81q.69-.47 1.32-.42"/></g>
    <g transform="rotate(-48)"><g class="part"><path d="M3.15-1.64a3.55 3.55 0 0 1 .4 1.64" stroke="#ECA764" stroke-width=".19" fill="none"/><circle cx="3.55" r=".47" fill="#FFD491"/><circle cx="3.42" cy="-.14" r=".105" fill="#FFF3D2"/></g></g>
    <g transform="scale(-1 1) rotate(-17)"><g class="part" style="--phase:.08"><circle cx="5.12" r=".77" fill="currentColor"/><path d="M4.49-.43a.77.77 0 0 0 1.34.77q-.94.07-1.34-.77Z" fill="#278E99"/><ellipse cx="5.12" rx="1.13" ry=".28" transform="rotate(-28 5.12 0)" stroke="#E3F4CA" stroke-width=".1" fill="none"/></g></g>
    <g transform="rotate(148)"><g class="part" style="--phase:.17"><path d="M6.81-2a7.1 7.1 0 0 1 .29 2" fill="none" stroke="#C68268" stroke-width=".14"/><circle cx="7.1" r=".55" fill="#DD826B"/><path d="m6.67-.09.83-.15" stroke="#F6BA8B" stroke-width=".13"/></g></g>
    <g transform="scale(-1 1) rotate(170)"><g class="part" style="--phase:.28"><circle cx="9.35" r=".31" fill="#F9EAC3"/><circle cx="9.9" cy="-.38" r=".11" fill="currentColor"/></g></g>
  </g>
</g>"##;

pub(super) const SIGNAL: &str = r##"
<defs>
  <clipPath id="sw-frame"><rect width="24" height="13.5"/></clipPath>
  <pattern id="sw-grid" width="1" height="1" patternUnits="userSpaceOnUse"><path d="M1 0H0v1" stroke="#515274" stroke-width=".045" fill="none"/></pattern>
  <path id="sw-half" d="M0 4.05c1.5 0 2.5 5.4 4 5.4"/>
  <path id="sw-down" d="M0 9.45c1.5 0 2.5-5.4 4-5.4s2.5 5.4 4 5.4"/>
  <g id="sw-teal"><use href="#sw-half" stroke="#152F42" stroke-width="1.35"/><use href="#sw-half" stroke="currentColor" stroke-width="1.04"/><use href="#sw-half" transform="translate(0 -.2)" stroke="#C0F4D6" stroke-width=".085"/><use href="#sw-half" stroke="#175D6A" stroke-width=".075" stroke-dasharray=".06 .19"/></g>
  <g id="sw-knot" fill="none" stroke-linecap="butt"><use href="#sw-teal"/><use href="#sw-down" stroke="#512F4E" stroke-width="1.35"/><use href="#sw-down" stroke="#EF8A76" stroke-width="1.04"/><use href="#sw-down" transform="translate(0 -.2)" stroke="#FFF2BA" stroke-width=".09"/><use href="#sw-down" stroke="#A45360" stroke-width=".075" stroke-dasharray=".16 .12"/><use href="#sw-teal" transform="translate(8 0) scale(-1 1)"/></g>
  <path id="sw-echo" d="M0 0c2-1.5 2 1.5 4 0s2 1.5 4 0" fill="none"/>
</defs>
<g clip-path="url(#sw-frame)" stroke="none">
  <rect width="24" height="13.5" fill="#222339"/><rect width="24" height="13.5" fill="url(#sw-grid)"/>
  <path d="M0 2h24M0 11.5h24" fill="none" stroke="#797392" stroke-width=".08" stroke-dasharray=".12 .24"/>
  <g stroke="#A39BCD" stroke-width=".14">
    <g transform="translate(24 2) scale(-1 .67)"><g class="part" style="--phase:.18"><use href="#sw-echo"/><use href="#sw-echo" x="8"/><use href="#sw-echo" x="16"/><use href="#sw-echo" x="24"/></g></g>
    <g transform="translate(0 11.5) scale(1 -.67)"><g class="part" style="--phase:.36"><use href="#sw-echo"/><use href="#sw-echo" x="8"/><use href="#sw-echo" x="16"/><use href="#sw-echo" x="24"/></g></g>
  </g>
  <path d="M0 6.75h24" fill="none" stroke="#DFBA83" stroke-width=".095" stroke-dasharray=".32 .19"/>
  <g class="part"><use href="#sw-knot" x="-8"/><use href="#sw-knot"/><use href="#sw-knot" x="8"/><use href="#sw-knot" x="16"/><use href="#sw-knot" x="24"/><use href="#sw-knot" x="32"/></g>
</g>"##;
