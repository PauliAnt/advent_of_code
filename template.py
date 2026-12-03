def read_data(fname):
    with open(fname) as file:
        lines = [line.removesuffix("\n") for line in file]
    return lines

def task1(fname):
    lines = read_data(fname)


def task2(fname):
    lines = read_data(fname)



def main():
    fname = "2026/day1/test.txt"
    task1(fname)
    task2(fname)


if __name__ == "__main__":
    main()