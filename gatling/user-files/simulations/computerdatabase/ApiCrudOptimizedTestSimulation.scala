package computerdatabase

import io.gatling.core.Predef._
import io.gatling.http.Predef._
import scala.concurrent.duration._

class ApiCrudOptimizedTestSimulation extends Simulation {

  // Configuração HTTP com timeouts maiores
  val httpProtocol = http
    .baseUrl("http://127.0.0.1:8080")
    .acceptHeader("application/json")
    .contentTypeHeader("application/json")
    .userAgentHeader("Gatling Load Test Optimized")

  // Cenário de Registro de Usuários com menor concorrência
  val registerScenario = scenario("Registro Otimizado - 10k Requisições")
    .feed(csv("users.csv").circular)
    .exec(
      http("Register User")
        .post("/api/register")
        .body(StringBody("""{"username": "${username}", "password": "${password}"}"""))
        .check(status.in(200, 201))
        .check(jsonPath("$.user_id").optional.saveAs("user_id"))
    )

  // Cenário completo de funcionalidades com usuários limitados
  val fullTestScenario = scenario("Teste Completo de Funcionalidades")
    .feed(csv("limited_users.csv").circular)
    .exec(
      http("Register User")
        .post("/api/register")
        .body(StringBody("""{"username": "${username}", "password": "${password}"}"""))
        .check(status.in(200, 201))
        .check(jsonPath("$.user_id").optional.saveAs("user_id"))
    )
    .pause(1)
    .exec(
      http("Login User")
        .post("/api/login")
        .body(StringBody("""{"username": "${username}", "password": "${password}"}"""))
        .check(status.is(200))
        .check(jsonPath("$.token").saveAs("token"))
    )
    .pause(1)
    .exec(
      http("Check Balance")
        .get("/api/balance")
        .header("Authorization", "Bearer ${token}")
        .check(status.is(200))
    )
    .pause(1)
    .exec(
      http("Sell Operation")
        .post("/api/sell")
        .header("Authorization", "Bearer ${token}")
        .body(StringBody("""{"amount": 100.0}"""))
        .check(status.is(200))
    )
    .pause(1)
    .exec(
      http("Buy Operation")
        .post("/api/buy")
        .header("Authorization", "Bearer ${token}")
        .body(StringBody("""{"amount": 50.0}"""))
        .check(status.is(200))
    )
    .pause(1)
    .exec(
      http("Final Balance Check")
        .get("/api/balance")
        .header("Authorization", "Bearer ${token}")
        .check(status.is(200))
    )

  // Configuração otimizada - 10.000 registros com concorrência controlada
  setUp(
    registerScenario.inject(
      constantUsersPerSec(100).during(100.seconds)
    )
  ).protocols(httpProtocol)
    .maxDuration(180.seconds)
    .assertions(
      global.responseTime.max.lt(30000),
      global.responseTime.mean.lt(5000),
      global.successfulRequests.percent.gt(80)
    )

  // Configuração alternativa - Teste de funcionalidades completas
  /*
  setUp(
    fullTestScenario.inject(
      rampUsers(500) during (60 seconds)
    )
  ).protocols(httpProtocol)
    .maxDuration(120 seconds)
    .assertions(
      global.responseTime.max.lt(10000),
      global.responseTime.mean.lt(2000),
      global.successfulRequests.percent.gt(90)
    )
  */
}
