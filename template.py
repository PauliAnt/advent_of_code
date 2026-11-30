def task1(fname):
    with open(fname) as file:
        lines = file.readlines()


def task2(fname):
    with open(fname) as file:
        lines = file.readlines()



def main():
    fname = "2026/dayN/test.txt"
    task1(fname)
    task2(fname)


if __name__ == "__main__":
    main()