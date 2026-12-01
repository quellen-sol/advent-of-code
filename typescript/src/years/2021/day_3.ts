import { Solution } from "../../solution";
import { removeByIndexList } from "../../utils/arrays";

// Index = position in digit (but need to rev for calculations)
type DigitMappings = {
    ones: number,
    zeros: number,
}[];

export class Day3Solution2021 extends Solution<number, number> {
    constructor(inputPath: string) {
        super(inputPath);
    }

    part1(): number {
        const mappings = Array.from({ "length": (this.lines().next().value as string).length }, () => ({
            ones: 0,
            zeros: 0
        })) satisfies DigitMappings;
        for (const line of this.lines()) {
            for (let i = 0; i < line.length; i++) {
                switch (line[i]!) {
                    case "0": {
                        mappings[i]!.zeros++;
                        break;
                    }
                    case "1": {
                        mappings[i]!.ones++;
                        break;
                    }
                    default:
                        throw new Error("UNREACHABLE - Digit is not 0 or 1");
                }
            }
        }


        let gamma = 0;
        let epsilon = 0;
        for (let i = mappings.length - 1; i >= 0; i--) {
            const exp = (mappings.length - 1) - i;
            const mapping = mappings[i]!;
            if (mapping.ones > mapping.zeros) {
                gamma += 2 ** exp;
            } else {
                epsilon += 2 ** exp;
            }
        }

        return gamma * epsilon;
    }

    part2(): number {
        const mappings = Array.from({ "length": (this.lines().next().value as string).length }, () => ({
            ones: 0,
            zeros: 0
        })) satisfies DigitMappings;
        for (const line of this.lines()) {
            for (let i = 0; i < line.length; i++) {
                switch (line[i]!) {
                    case "0": {
                        mappings[i]!.zeros++;
                        break;
                    }
                    case "1": {
                        mappings[i]!.ones++;
                        break;
                    }
                    default:
                        throw new Error("UNREACHABLE - Digit is not 0 or 1");
                }
            }
        }

        let oxygenCandidates = Array.from(this.lines());
        let co2Candidates = [...oxygenCandidates];
        for (let i = 0; i < mappings.length; i++) {
            const mapping = mappings[i]!;
            const [mostCommon, leastCommon] = mapping.ones > mapping.zeros || mapping.ones === mapping.zeros ? ["1", "0"] : ["0", "1"];

            if (oxygenCandidates.length > 1) {
                oxygenCandidates = oxygenCandidates.filter((v) => v[i] === mostCommon);
            }
            if (co2Candidates.length > 1) {
                co2Candidates = co2Candidates.filter((v) => v[i] === leastCommon);
            }
        }


        return binStringToDec(oxygenCandidates[0]!) * binStringToDec(co2Candidates[0]!)
    }
}

function binStringToDec(s: string): number {
    let exp = 0;
    let result = 0;
    for (let i = s.length - 1; i >= 0; i--) {
        const digit = +s[i]!;
        result += (2 ** exp) * digit;
        exp++;
    }

    return result;
}