import { Solution } from "../../solution";

export class Day1Solution2026 extends Solution<number, number> {
    constructor(inputPath: string) {
        super(inputPath);
    }

    part1(): number {
        const freqs: Record<number, number> = {};
        for (const n of this.lines()) {
            const p = +n;
            if (freqs[p] === undefined) {
                freqs[p] = 1;
            } else {
                freqs[p]++;
            }
        }

        return Object.entries(freqs).sort((a, b) => b[1] - a[1]).slice(0, 3).reduce<number>((a, c) => a * (+c[0]), 1);
    }

    part2(): number {
        const freqs: Record<number, number> = {};
        for (const n of this.lines()) {
            const p = +n;
            if (freqs[p] === undefined) {
                freqs[p] = 1;
            } else {
                freqs[p]++;
            }
        }

        return Object.entries(freqs).sort((a, b) => a[1] - b[1]).slice(0, 3).reduce<number>((a, c) => a * (+c[0]), 1);
    }
}
