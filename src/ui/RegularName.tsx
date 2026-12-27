import { REGULARS } from "../chat/regulars";
import type { RegularId } from "../chat/types";

/** A regular's name, always marked as AI. */
export function RegularName({ id }: { id: RegularId }) {
  const { name, role } = REGULARS[id];
  return (
    <>
      <abbr className="badge" title={`AI, ${role}`}>
        AI
      </abbr>{" "}
      <span className={`name ${id}`}>{name}</span>
    </>
  );
}
