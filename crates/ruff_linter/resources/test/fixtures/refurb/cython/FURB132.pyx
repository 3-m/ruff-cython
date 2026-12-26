# FURB132: check-and-remove-from-set - Use set.discard() instead of if x in set: set.remove(x)

# Case 1: Check before removing (should fire)
s = set()
if "x" in s:  # FURB132
    s.remove("x")

# Case 2: With variable (should fire)
var = "y"
if var in s:  # FURB132
    s.remove(var)

# Case 3: No diagnostic - already using discard
s.discard("x")

# Case 4: No diagnostic - removing different value
if "x" in s:
    s.remove("y")

# Case 5: No diagnostic - with else clause (side effect)
if "x" in s:
    s.remove("x")
else:
    print("not found")

# Cython cdef case
cdef remove_cdef():
    s = {"a", "b", "c"}
    if "a" in s:  # FURB132
        s.remove("a")

# Cython cpdef case
cpdef remove_cpdef():
    s = {"a", "b", "c"}
    if "a" in s:  # FURB132
        s.remove("a")

# Case 6: In Cython cdef class
cdef class SetManager:
    def safe_remove(self, item):
        s = set()
        if item in s:  # FURB132
            s.remove(item)
