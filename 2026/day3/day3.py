class Grid:
    def __init__(self, M, N):
        self.M = M
        self.N = N
        self.grid = [False] * M * N

    def set_tree(self, x, y):
        self.grid[y * self.M + x] = True

    def get(self, x, y):
        if x < self.M and x >= 0 and y < self.N and y >= 0:
            return self.grid[y * self.M + x]
        else:
            return False

    def print(self):
        for yy in range(self.N):
            for xx in range(self.M):
                print("#" if self.get(xx, yy) else ".", end="")
            print("")

    def find_all_squares(self, rotated=False):

        squares = 0
        for xx in range(self.M):
            for yy in range(self.N):
                if self.get(xx, yy):
                    if rotated:
                        squares += len(self.scan_squares_rotated(xx, yy))
                    else:
                        squares += len(self.scan_squares(xx, yy))
        return squares

    def scan_squares(self, x, y):
        # Function that checks all possible side lenghts for a square
        squares = []
        # Check all possible side lengths
        for dx in range(1, self.M - x):
            if self.get(x + dx, y) and self.get(x, y + dx) and self.get(x + dx, y + dx):
                squares.append(dx)
        return squares

    def scan_squares_rotated(self, x, y):
        # Function that checks all possible side lenghts for a square
        squares = []
        # Check all possible side lengths
        for d in range(1, max((self.M - x), (self.N - y))):
            # Rotate the hypothetical end points by one pixel at a time
            for r in range(d):
                dx = d - r
                dy = r
                # Check if all corners have trees (checks clockwise)
                if (
                    self.get(x + dx, y + dy)
                    and self.get(x + dx - dy, y + dy + dx)
                    and self.get(x - dy, y + dx)
                ):
                    squares.append(d)
        return squares


def read_data(fname):
    with open(fname) as file:
        lines = [line.removesuffix("\n") for line in file]

    grid = Grid(len(lines[0]), len(lines))
    for yy, line in enumerate(lines):
        for xx, char in enumerate(line):
            if char == "#":
                grid.set_tree(xx, yy)

    return grid


def task1(fname):
    grid = read_data(fname)
    print(grid.find_all_squares())


def task2(fname):
    grid = read_data(fname)
    print(grid.find_all_squares(rotated=True))


def main():
    fname = "2026/day3/input.txt"
    task1(fname)
    task2(fname)


if __name__ == "__main__":
    main()
