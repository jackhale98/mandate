// What a big thing came to, told by someone (DEC-121): a crisis that ended in
// the night, or the player's first law, one at a time before the recap. The
// person's portrait and what they say above a box with what happened, as the
// record has it, and what the paper made of it. Who speaks and every word is
// the engine's (`RecapView.moments`); this only shows them in order.
import { useEffect, useRef, useState } from "react";
import type { MomentView } from "../../engine/protocol/MomentView";
import { useGame } from "../../state/gameStore";
import { capital } from "../DecisionSheet";
import { roleText } from "../CharacterSheet";
import { useModalFocus } from "../modalFocus";
import { WhyButton } from "../why/WhyButton";
import { useWhy } from "../why/whyStore";
import { StageTop, useTyped } from "./Stage";

export function MomentSheet() {
  const open = useGame((s) => s.momentsOpen);
  const r = useGame((s) => s.recap);
  if (!open || !r || r.moments.length === 0) return null;
  return <Moments key={r.turn} list={r.moments} />;
}

function Moments({ list }: { list: MomentView[] }) {
  const tr = useGame((s) => s.tr);
  const close = useGame((s) => s.closeMoments);
  const whyOpen = useWhy((s) => s.open !== null);
  const [at, setAt] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const go = useRef<HTMLButtonElement>(null);
  const m = list[Math.min(at, list.length - 1)] as MomentView;
  const line = m.line ? tr.event(m.line.key, m.line.args) : null;
  const { typed, typing, finish } = useTyped(line);
  const title = capital(tr.event(m.title.key, m.title.args));
  const text = capital(tr.event(m.text.key, m.text.args));
  const name = m.person ? m.person.name || tr.t(m.person.role_key) : null;
  useModalFocus(box, true, go);
  const next = () => (at + 1 < list.length ? setAt(at + 1) : close());
  // The first press shows the rest of the line, the next one goes on (as in a conversation).
  const advance = () => (typing ? finish() : next());
  const latest = useRef(close);
  useEffect(() => {
    latest.current = close;
  });
  useEffect(() => {
    if (whyOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      e.preventDefault();
      latest.current();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [whyOpen]);
  return (
    <div ref={box} className="scn-layer dlg-layer dlg-portrait mom-layer mom-modal" role="dialog" aria-modal={whyOpen ? "false" : "true"} aria-labelledby="moment-title" data-testid="moment" data-kind={m.kind}>
      <StageTop face={m.person} said={line} typed={typed} onAdvance={advance} testId="moment-bubble" />
      <div className="scn-box-wrap mom-box-wrap">
        {name && (
          <div className="dlg-plate dlg-frame">
            <p className="dlg-name" data-testid="moment-speaker">
              {name}
            </p>
          </div>
        )}
        <section className="dlg-box dlg-frame scn-box">
          <header className="dlg-head">
            <p className="dlg-sub">
              {m.person?.name && <>{roleText(tr, m.person)} · </>}
              {tr.t(`ui-moment-kind-${m.kind}`)}
              {list.length > 1 && <> · {tr.t("ui-moment-of", { n: at + 1, all: list.length })}</>}
            </p>
            <button type="button" className="dlg-close" onClick={close} aria-label={tr.t("ui-close")} data-testid="moment-x">
              ✕
            </button>
          </header>
          <div className="dlg-body mom-body">
            <div aria-live="polite">
              <h2 id="moment-title" className="mom-title">
                {title}
              </h2>
              <p className="mom-text" data-testid="moment-text">
                {text} <WhyButton event={m.event ?? null} inline about={text} />
              </p>
              {line && <p className="visually-hidden">{name ? tr.t("ui-dlg-says", { name, line }) : line}</p>}
              {m.headline && (
                <p className="mom-paper" data-testid="moment-paper">
                  <span className="scn-label">{tr.t("ui-moment-paper")}</span> “{tr.event(m.headline.key, m.headline.args)}”
                </p>
              )}
            </div>
            <ul className="dlg-choices">
              <li className="dlg-item dlg-item-continue">
                <button ref={go} type="button" className="dlg-choice" onClick={advance} data-testid="moment-continue">
                  {tr.t("ui-continue-game")}
                </button>
              </li>
            </ul>
          </div>
        </section>
      </div>
    </div>
  );
}
