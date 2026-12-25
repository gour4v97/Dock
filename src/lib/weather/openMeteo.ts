export type TemperatureUnit = 'celsius' | 'fahrenheit';

export type CurrentWeather = {
  temperature: number;
  unit: '°C' | '°F';
  description: string;
  symbol: string;
  location: string;
};

type CachedWeather = {
  savedAt: number;
  value: CurrentWeather;
};

const CACHE_DURATION = 30 * 60 * 1000;

function weatherDescription(code: number) {
  if (code === 0) {
    return { description: 'Clear', symbol: '☀' };
  }

  if ([1, 2].includes(code)) {
    return { description: 'Partly cloudy', symbol: '◐' };
  }

  if (code === 3) {
    return { description: 'Cloudy', symbol: '☁' };
  }

  if ([45, 48].includes(code)) {
    return { description: 'Fog', symbol: '≈' };
  }

  if ([51, 53, 55, 56, 57].includes(code)) {
    return { description: 'Drizzle', symbol: '☂' };
  }

  if ([61, 63, 65, 66, 67, 80, 81, 82].includes(code)) {
    return { description: 'Rain', symbol: '☂' };
  }

  if ([71, 73, 75, 77, 85, 86].includes(code)) {
    return { description: 'Snow', symbol: '❄' };
  }

  if ([95, 96, 99].includes(code)) {
    return { description: 'Thunderstorm', symbol: '⚡' };
  }

  return { description: 'Unknown', symbol: '•' };
}

function getCacheKey(city: string, unit: TemperatureUnit) {
  return `dock-weather:${city.trim().toLowerCase()}:${unit}`;
}

function readCache(
  city: string,
  unit: TemperatureUnit
): CurrentWeather | null {
  try {
    const raw = localStorage.getItem(getCacheKey(city, unit));

    if (!raw) return null;

    const cached = JSON.parse(raw) as CachedWeather;

    if (Date.now() - cached.savedAt > CACHE_DURATION) {
      return null;
    }

    return cached.value;
  } catch {
    return null;
  }
}

function writeCache(
  city: string,
  unit: TemperatureUnit,
  value: CurrentWeather
) {
  try {
    const cached: CachedWeather = {
      savedAt: Date.now(),
      value
    };

    localStorage.setItem(
      getCacheKey(city, unit),
      JSON.stringify(cached)
    );
  } catch {
    // Ignore cache write failures.
  }
}

export async function getCurrentWeather(
  city: string,
  unit: TemperatureUnit
): Promise<CurrentWeather> {
  const cleanCity = city.trim();

  if (cleanCity.length < 2 || cleanCity.length > 100) {
    throw new Error('Enter a valid city');
  }

  const cached = readCache(cleanCity, unit);

  if (cached) {
    return cached;
  }

  const geocodingUrl =
    'https://geocoding-api.open-meteo.com/v1/search?' +
    new URLSearchParams({
      name: cleanCity,
      count: '1',
      language: 'en',
      format: 'json'
    });

  const geocodingResponse = await fetch(geocodingUrl);

  if (!geocodingResponse.ok) {
    throw new Error('Could not find the weather location');
  }

  const geocoding = await geocodingResponse.json();
  const place = geocoding.results?.[0];

  if (
    !place ||
    typeof place.latitude !== 'number' ||
    typeof place.longitude !== 'number'
  ) {
    throw new Error(`No weather location found for "${cleanCity}"`);
  }

  const forecastUrl =
    'https://api.open-meteo.com/v1/forecast?' +
    new URLSearchParams({
      latitude: String(place.latitude),
      longitude: String(place.longitude),
      current: 'temperature_2m,weather_code',
      temperature_unit: unit,
      timezone: 'auto'
    });

  const forecastResponse = await fetch(forecastUrl);

  if (!forecastResponse.ok) {
    throw new Error('Could not load current weather');
  }

  const forecast = await forecastResponse.json();
  const temperature = Number(forecast.current?.temperature_2m);
  const code = Number(forecast.current?.weather_code);

  if (!Number.isFinite(temperature) || !Number.isFinite(code)) {
    throw new Error('Weather service returned invalid data');
  }

  const condition = weatherDescription(code);

  const value: CurrentWeather = {
    temperature: Math.round(temperature),
    unit: unit === 'fahrenheit' ? '°F' : '°C',
    description: condition.description,
    symbol: condition.symbol,
    location: [place.name, place.admin1]
      .filter(Boolean)
      .join(', ')
  };

  writeCache(cleanCity, unit, value);

  return value;
}
