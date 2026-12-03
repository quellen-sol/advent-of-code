import { Solution } from "../../solution";

export class Day2Solution2026 extends Solution<number, number> {
    constructor(inputPath: string) {
        super(inputPath);
    }

    part1(): number {
        return this.chars().map(colorFromStr).reduce<State>((a, c) => {
            a.travelled += distance(a.position, c);
            a.position = colorFromNumber(a.travelled % 6);

            return a;
        }, {
            position: Color.Red,
            travelled: 0,
        }).travelled
    }

    part2(): number {
        return Array.from(this.chars()).sort((a, b) => {
            if (a === b) {
                return 0;
            } else if (a === "r") {
                return -1;
            } else if (b === "r") {
                return 1;
            } else {
                return colorFromStr(b) - colorFromStr(a)
            }
        }).map(colorFromStr).reduce<State>((a, c) => {
            a.travelled += distance(a.position, c);
            a.position = colorFromNumber(a.travelled % 6);

            return a;
        }, {
            position: Color.Red,
            travelled: 0,
        }).travelled
    }
}

type State = {
    position: Color,
    travelled: number,
}

enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

function colorFromNumber(n: number): Color {
    switch (n) {
        case 0: {
            return Color.Red;
        }
        case 1: {
            return Color.Orange;
        }
        case 2: {
            return Color.Yellow;
        }
        case 3: {
            return Color.Green;
        }
        case 4: {
            return Color.Blue;
        }
        case 5: {
            return Color.Violet;
        }
        default: {
            throw new Error(`UNREACHABLE: number (${n}) should be one of the colors`);
        }
    }
}

function colorFromStr(s: string): Color {
    switch (s) {
        case "r": {
            return Color.Red;
        }
        case "o": {
            return Color.Orange;
        }
        case "y": {
            return Color.Yellow;
        }
        case "g": {
            return Color.Green;
        }
        case "b": {
            return Color.Blue;
        }
        case "v": {
            return Color.Violet;
        }
        default: {
            throw new Error(`UNREACHABLE: char (${s}) should be one of the colors`);
        }
    }
}

/**
 * "Color distance" from a **to** b
 */
function distance(a: Color, b: Color): number {
    let b_mod = b;
    if (b < a) {
        b_mod += 6;
    }

    return (b_mod - a) || 6
}