#!/usr/bin/env bash
# Database test runner script

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Configuration
DB_CONTAINER="iron-test-db"
COMPOSE_FILE="docker-compose.test.yml"
MAX_WAIT=30

echo -e "${GREEN}=== Iron Database Test Runner ===${NC}\n"

# Function to wait for database
wait_for_db() {
    echo -e "${YELLOW}Waiting for database...${NC}"
    local count=0
    until docker-compose -f $COMPOSE_FILE exec -T test-db pg_isready -U test -d iron_test > /dev/null 2>&1; do
        count=$((count+1))
        if [ $count -gt $MAX_WAIT ]; then
            echo -e "${RED}Database failed to start after ${MAX_WAIT}s${NC}"
            exit 1
        fi
        echo -n "."
        sleep 1
    done
    echo -e "\n${GREEN}Database ready!${NC}\n"
}

# Parse command line arguments
RUN_MODE="full"
TEST_FILTER=""

while [[ $# -gt 0 ]]; do
    case $1 in
        --quick)
            RUN_MODE="quick"
            shift
            ;;
        --cleanup-only)
            RUN_MODE="cleanup"
            shift
            ;;
        --filter)
            TEST_FILTER="$2"
            shift 2
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: $0 [--quick] [--cleanup-only] [--filter TEST_NAME]"
            exit 1
            ;;
    esac
done

# Cleanup function
cleanup() {
    echo -e "\n${YELLOW}Cleaning up...${NC}"
    docker-compose -f $COMPOSE_FILE down -v > /dev/null 2>&1
    echo -e "${GREEN}Cleanup complete${NC}"
}

# Cleanup-only mode
if [ "$RUN_MODE" = "cleanup" ]; then
    cleanup
    exit 0
fi

# Trap to ensure cleanup on exit
trap cleanup EXIT

# Start database
echo -e "${YELLOW}Starting test database...${NC}"
docker-compose -f $COMPOSE_FILE up -d

# Wait for database to be ready
wait_for_db

# Run migrations if not in quick mode
if [ "$RUN_MODE" != "quick" ]; then
    echo -e "${YELLOW}Running migrations...${NC}"
    cd iron-core
    sqlx migrate run --database-url postgres://test:test@localhost:5433/iron_test || true
    cd ..

    # Load fixtures
    echo -e "${YELLOW}Loading test fixtures...${NC}"
    PGPASSWORD=test psql -h localhost -p 5433 -U test -d iron_test \
        -f iron-core/tests/fixtures/01_init.sql > /dev/null 2>&1 || true
    PGPASSWORD=test psql -h localhost -p 5433 -U test -d iron_test \
        -f iron-core/tests/fixtures/02_seed.sql > /dev/null 2>&1 || true
fi

# Run tests
echo -e "${YELLOW}Running database tests...${NC}\n"
cd iron-core

if [ -n "$TEST_FILTER" ]; then
    cargo test --test db_integration $TEST_FILTER -- --test-threads=1 --nocapture
else
    cargo test --test db_integration -- --test-threads=1 --nocapture
fi

TEST_RESULT=$?

cd ..

# Report results
echo ""
if [ $TEST_RESULT -eq 0 ]; then
    echo -e "${GREEN}=== All tests passed! ===${NC}"
else
    echo -e "${RED}=== Tests failed with exit code $TEST_RESULT ===${NC}"
fi

exit $TEST_RESULT
