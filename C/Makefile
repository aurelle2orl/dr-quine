#MAKEFLAGS += --silent

CC = gcc
CFLAGS = -Wall -Wextra -Werror

SRC_DIR = src/
SRC = Colleen.c Grace.c Sully.c

OBJ_DIR = .obj/
OBJ = $(SRC:%.c=$(OBJ_DIR)%.o)

OUTPUT = $(SRC:%.c=%)

.PHONY : all clean fclean re

all: $(OUTPUT)

$(OUTPUT): $(OBJ)
	$(CC) $(CFLAGS) $(OBJ_DIR)$@.o -o $@

$(OBJ_DIR)%.o: $(SRC_DIR)%.c
	mkdir -p .obj
	$(CC) $(CFLAGS) -c $< -o $@

clean:
	rm -rf .obj

fclean: clean
	rm -f $(OUTPUT)

re:
	$(MAKE) fclean
	$(MAKE) all
