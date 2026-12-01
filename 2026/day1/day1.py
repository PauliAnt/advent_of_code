from collections import Counter


def read_data(fname):
    with open(fname) as file:
        lines = file.readlines()
    nums = [int(num) for num in lines]
    return nums


def task1(fname):
    nums = read_data(fname)
    counter = Counter(nums)
    keys = [x[0] for x in counter.most_common(n=3)]
    print(keys[0] * keys[1] * keys[2])


def task2(fname):
    nums = read_data(fname)
    counter = Counter(nums)
    keys = [x[0] for x in counter.most_common()[::-1]]
    print(keys[0] * keys[1] * keys[2])


def main():
    fname = "2026/day1/input.txt"
    task1(fname)
    task2(fname)


if __name__ == "__main__":
    main()
