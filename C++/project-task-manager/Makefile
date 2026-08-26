# Makefile — lets you type "make" instead of the full g++ command.
# "make clean" removes the built binary.

CXX = g++
CXXFLAGS = -std=c++17 -Wall
TARGET = taskmanager
SOURCES = src/main.cpp src/Task.cpp

$(TARGET): $(SOURCES)
	$(CXX) $(CXXFLAGS) $(SOURCES) -o $(TARGET)

clean:
	rm -f $(TARGET)

.PHONY: clean
