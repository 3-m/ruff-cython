# Test PLW0120: useless-else-on-loop

# Plain Python: else after loop WITH break - should NOT fire
for x in range(5):
    if x == 10:
        break
else:
    print("No break")

# Cython cdef loop - no break possible, so else is useless
cdef check_loop():
    for i in range(10):
        pass
    else:  # PLW0120
        print("Done")

# Cython cpdef function - no break possible
cpdef loop_example():
    for item in [1, 2, 3]:
        continue
    else:  # PLW0120
        x = 1

# In cdef class - no break in loop
cdef class LoopChecker:
    def check(self):
        for x in range(5):
            pass  # No break
        else:  # PLW0120
            pass

# Negative case: else with break
for i in range(10):
    if i == 5:
        break
else:
    print("Not shown")
