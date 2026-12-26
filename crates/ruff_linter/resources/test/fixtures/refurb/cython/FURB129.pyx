# FURB129: readlines-in-for - Use for line in file instead of for line in file.readlines()

# Case 1: for loop with readlines() (should fire)
with open("file.txt") as f:
    for line in f.readlines():  # FURB129
        print(line)

# Case 2: With Path (should fire)
from pathlib import Path
with Path("file.txt").open() as f:
    for line in f.readlines():  # FURB129
        pass

# Case 3: List comprehension with readlines (should fire)
with open("file.txt") as f:
    lines = [line.strip() for line in f.readlines()]  # FURB129

# Case 4: No diagnostic - already optimal
with open("file.txt") as f:
    for line in f:
        pass

# Case 5: No diagnostic - readlines with argument (may have side effects)
with open("file.txt") as f:
    for line in f.readlines(10):
        pass

# Cython cdef case
cdef read_lines_cdef():
    with open("file.txt") as f:
        for line in f.readlines():  # FURB129
            pass

# Cython cpdef case
cpdef read_lines_cpdef():
    with open("file.txt") as f:
        for line in f.readlines():  # FURB129
            pass

# Case 6: In Cython cdef class
cdef class FileReader:
    def read_all(self):
        with open("file.txt") as f:
            for line in f.readlines():  # FURB129
                pass
