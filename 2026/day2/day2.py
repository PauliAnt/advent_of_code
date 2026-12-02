from collections import Counter


def read_data(fname):
    with open(fname) as file:
        lines = [line.removesuffix("\n") for line in file]
    return lines


def next_dist(a, b, mapping):
    return 6 if b == a else (mapping.find(b) - mapping.find(a)) % len(mapping)


def robot_distance(program, mapping):
    d = 0
    d += next_dist("r", program[0], mapping)
    for ii in range(len(program) - 1):
        d += next_dist(program[ii], program[ii + 1], mapping)
    return d


def task1(fname):
    mapping = "roygbv"
    program = read_data(fname)[0]

    print(robot_distance(program, mapping))


def task2(fname):
    mapping = "roygbv"
    program = read_data(fname)[0]

    counts = Counter(program)
    order = mapping[0] + mapping[-1:0:-1]

    program = ""
    for char in order:
        program += char * counts[char]

    print(robot_distance(program, mapping))


def main():
    fname = "2026/day2/input.txt"
    task1(fname)
    task2(fname)


if __name__ == "__main__":
    main()
