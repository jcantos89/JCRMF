import { describe, expect, it } from "vitest";
import { fitWithin } from "./image";

describe("logo", () => {
  it("reduz mantendo a proporção e nunca amplia", () => {
    expect(fitWithin(1024, 512)).toEqual({ w: 256, h: 128 });
    expect(fitWithin(300, 900)).toEqual({ w: 85, h: 256 });
    expect(fitWithin(120, 80)).toEqual({ w: 120, h: 80 });
    expect(fitWithin(5000, 1)).toEqual({ w: 256, h: 1 });
    expect(fitWithin(0, 10)).toEqual({ w: 0, h: 0 });
  });
});
