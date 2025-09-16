package computerdatabase

import io.gatling.core.Predef._
import io.gatling.http.Predef._
import scala.concurrent.duration._

class ApiCrudLoadTestSimulation extends Simulation {

  // Configuração HTTP
  val httpProtocol = http
    .baseUrl("http://127.0.0.1:8080")
    .acceptHeader("application/json")
    .contentTypeHeader("application/json")
    .userAgentHeader("Gatling Load Test")

  // Cenário de Registro de Usuários
  val registerScenario = scenario("Registro de Usuários - 10k Requisições")
    .feed(csv("users.csv").circular)
    .exec(
      http("Register User")
        .post("/api/register")
        .body(StringBody("""{"username": "${username}", "password": "${password}"}"""))
        .check(status.in(200, 201))
        .check(jsonPath("$.user_id").optional.saveAs("user_id"))
    )

  // Cenário de Login
  val loginScenario = scenario("Login de Usuários")
    .feed(csv("users.csv").circular)
    .exec(
      http("Login User")
        .post("/api/login")
        .body(StringBody("""{"username": "${username}", "password": "${password}"}"""))
        .check(status.is(200))
        .check(jsonPath("$.token").saveAs("token"))
        .check(jsonPath("$.user_id").saveAs("user_id"))
    )

  // Cenário de Operações Autenticadas
  val authenticatedOpsScenario = scenario("Operações Autenticadas")
    .feed(csv("users.csv").circular)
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

  // Configuração da simulação principal - 10.000 registros
  setUp(
    registerScenario.inject(
      constantUsersPerSec(500) during (20 seconds)
    )
  ).protocols(httpProtocol)
    .maxDuration(60 seconds)
    .assertions(
      global.responseTime.max.lt(5000),
      global.responseTime.mean.lt(1000),
      global.successfulRequests.percent.gt(95)
    )

  // Configuração alternativa - Teste completo de funcionalidades
  /*
  setUp(
    registerScenario.inject(
      rampUsers(1000) during (30 seconds)
    ),
    loginScenario.inject(
      nothingFor(35 seconds),
      rampUsers(500) during (20 seconds)
    ),
    authenticatedOpsScenario.inject(
      nothingFor(60 seconds),
      rampUsers(200) during (30 seconds)
    )
  ).protocols(httpProtocol)
    .maxDuration(180 seconds)
    .assertions(
      global.responseTime.max.lt(5000),
      global.responseTime.mean.lt(1000),
      global.successfulRequests.percent.gt(95)
    )
  */
}
