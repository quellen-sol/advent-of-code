import { Solution } from "../../solution";
import { windows } from "../../utils/arrays";

export class Day1Solution2021 extends Solution<number, number> {
    constructor(inputPath: string) {
        super(inputPath);
    }

    part1(): number {
        return windows(Array.from(this.lines().map((v) => +v)), 2).reduce((a, c) => c.window[1]! > c.window[0]! ? a + 1 : a, 0);
    }

    part2(): number {
        const sums = Array.from(
            windows(
                Array.from(
                    this.lines().map(
                        (v) => +v
                    )
                ), 3).map(
                    (w) => w.window.reduce(
                        (a, c) => a + c, 0)
                )
        );

        return windows(sums, 2).reduce((a, c) => c.window[1]! > c.window[0]! ? a + 1 : a, 0);
    }
}
