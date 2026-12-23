// C interface over bbpPairings: a TRF report in, "count\nwhite black\n..." out.
// Mirrors the pairing branch of the engine's own main(). No exception may cross
// into Rust.
#include <cstddef>
#include <cstring>
#include <list>
#include <sstream>
#include <string>
#include <utility>

#include "fileformats/trf.h"
#include "swisssystems/common.h"
#include "tournament/tournament.h"

namespace
{
  enum Status { OK = 0, NO_PAIRING = 1, BAD_INPUT = 2, TOO_SMALL = 3 };

  int copy(const std::string &text, char *out, std::size_t capacity, int status)
  {
    if (capacity == 0) return TOO_SMALL;
    const std::size_t length =
      text.size() < capacity ? text.size() : capacity - 1;
    std::memcpy(out, text.data(), length);
    out[length] = '\0';
    return text.size() < capacity ? status : TOO_SMALL;
  }
}

extern "C" int op_pair_dutch(const char *trf, char *out, std::size_t capacity)
{
  try
  {
    std::istringstream input(trf);
    tournament::Tournament tournament =
      fileformats::trf::readFile(input, true);
    if (tournament.initialColor == tournament::COLOR_NONE)
      return copy("initial colour is missing", out, capacity, BAD_INPUT);
    tournament.updateRanks();
    tournament.computePlayerData();

    const swisssystems::Info &info =
      swisssystems::getInfo(swisssystems::DUTCH);
    if (tournament.defaultAcceleration)
      for (tournament::round_index round{ };
          round <= tournament.playedRounds; ++round)
        info.updateAccelerations(tournament, round);

    // computeMatching consumes the tournament; sorting needs it afterwards.
    tournament::Tournament copyForSort(tournament);
    std::list<swisssystems::Pairing> pairs =
      info.computeMatching(std::move(tournament), nullptr);
    swisssystems::sortResults(pairs, copyForSort);

    std::ostringstream result;
    result << pairs.size() << '\n';
    for (const swisssystems::Pairing &pair : pairs)
    {
      result << pair.white + 1u << ' ';
      if (pair.white == pair.black) result << 0;
      else result << pair.black + 1u;
      result << '\n';
    }
    return copy(result.str(), out, capacity, OK);
  }
  catch (const swisssystems::NoValidPairingException &error)
  {
    return copy(error.what(), out, capacity, NO_PAIRING);
  }
  catch (const std::exception &error)
  {
    return copy(error.what(), out, capacity, BAD_INPUT);
  }
  catch (...)
  {
    return copy("unknown engine error", out, capacity, BAD_INPUT);
  }
}
